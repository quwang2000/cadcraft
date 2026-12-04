//! 诊断：dump 报存格式（proxy graphics）天正实体的文字和线段，定位「文字放大」和「横向线条」。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_render -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{dump_records, extract_text_entities, extract_text_v9, extract_wall_segments, parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 类分布
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for e in &ta {
        *counts.entry(e.dxf_class.clone()).or_default() += 1;
    }
    println!("=== 天正实体类分布（共 {}）===", ta.len());
    for (k, v) in &counts {
        println!("  {k}: {v}");
    }

    // 文字：字高统计 + 异常大的
    let mut total_texts = 0usize;
    let mut max_height = 0.0f64;
    let mut big_texts = Vec::new();
    for e in &ta {
        let texts = extract_text_entities(&e.graphic_data);
        total_texts += texts.len();
        for t in &texts {
            if t.height > max_height {
                max_height = t.height;
            }
            if t.height > 1000.0 {
                big_texts.push((e.dxf_class.clone(), e.handle, t.height, t.text.clone()));
            }
        }
    }
    println!("\n=== 文字统计 ===");
    println!("总数 {total_texts}，最大字高 {max_height:.1}mm");
    println!("字高 > 1000mm 的文字（{} 个，前 10）：", big_texts.len());
    for (cls, h, height, text) in big_texts.iter().take(10) {
        println!("  {cls} handle={h:X} height={height:.1} text={text:?}");
    }

    // 线段：总数 + 长的横向线段（dx 很大、dy 很小）
    let mut total_segs = 0usize;
    let mut horizontal_lines = Vec::new();
    for e in &ta {
        let segs = extract_wall_segments(&e.graphic_data);
        total_segs += segs.len();
        for (x1, y1, _, x2, y2, _) in &segs {
            let dx = (x2 - x1).abs();
            let dy = (y2 - y1).abs();
            if dx > 5000.0 && dy < 1.0 {
                horizontal_lines.push((e.dxf_class.clone(), e.handle, *x1, *y1, *x2, *y2, dx));
            }
        }
    }
    println!("\n=== 线段统计 ===");
    println!("总数 {total_segs}");
    println!("长横向线段（dx>5000 且 dy<1，{} 个，前 15）：", horizontal_lines.len());
    for (cls, h, x1, y1, x2, y2, dx) in horizontal_lines.iter().take(15) {
        println!("  {cls} handle={h:X} ({x1:.0},{y1:.0})->({x2:.0},{y2:.0}) dx={dx:.0}");
    }

    // 遍历所有实体，找 bounds 极端的（把 extents 撑大的元凶）
    println!("\n=== 极端坐标实体（|X|>100000 或 |Y|>100000）===");
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();
    println!("CANNOSCALE = {}  factor = {:.0}", d.header.str("CANNOSCALE", "1:1"), d.current_anno_scale().factor());
    // 找 X 坐标真正极端的（把 extents 撑到 -634624 / 557261 的元凶）
    let mut extreme = 0usize;
    for e in d.model.iter() {
        let b = cadcraft_doc::entity_bounds(&d, e, 0);
        if b.min.x < -300000.0 || b.max.x > 450000.0 {
            println!("  handle={} kind={:?} bounds=({:.0},{:.0})-({:.0},{:.0})", e.handle.hex(), e.kind, b.min.x, b.min.y, b.max.x, b.max.y);
            extreme += 1;
            if extreme >= 20 { break; }
        }
    }
    println!("（X 极端实体前 20，共至少 {extreme} 个）");

    // 墙坐标 vs 文字坐标，确定坐标单位（mm 还是图纸单位）
    println!("\n=== 墙坐标（text 流）vs 文字坐标 ===");
    for e in &ta {
        if e.dxf_class != "TCH_WALL" {
            continue;
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  TCH_WALL handle={:X} fixed={:?}", e.handle, f.fixed_fields);
            println!("    tail={:?}", f.tail_fields);
        }
    }

    // TCH_TEXT 的完整 fixed/tail 字段，确定字高比例
    println!("\n=== TCH_TEXT 完整字段（找比例）===");
    let mut tshown = 0usize;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" {
            continue;
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  handle={:X} fixed={:?} named={:?} tail={:?}", e.handle, f.fixed_fields, f.named_fields, f.tail_fields);
            tshown += 1;
            if tshown >= 3 {
                break;
            }
        }
    }

    // TCH_MTEXT 完整字段，找正确的 height
    println!("\n=== TCH_MTEXT 完整字段 ===");
    let mut mshown = 0usize;
    for e in &ta {
        if e.dxf_class != "TCH_MTEXT" {
            continue;
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  handle={:X} fixed={:?}", e.handle, f.fixed_fields);
            println!("    named={:?}", f.named_fields.iter().map(|(n, v)| (n.chars().take(15).collect::<String>(), v.chars().take(15).collect::<String>())).collect::<Vec<_>>());
            println!("    tail={:?}", f.tail_fields);
            mshown += 1;
            if mshown >= 3 {
                break;
            }
        }
    }

    // 所有天正实体的文字（type 38 + v9），找"门窗表"和字高异常的
    println!("\n=== 天正实体文字（找门窗表 + 字高异常）===");
    for e in &ta {
        let gtexts = extract_text_entities(&e.graphic_data);
        let vtexts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        let has_men = gtexts.iter().any(|t| t.text.contains("门窗"))
            || vtexts.iter().any(|t| t.text.contains("门窗"))
            || gtexts.iter().any(|t| t.height > 1000.0)
            || vtexts.iter().any(|t| t.height > 1000.0);
        if !has_men {
            continue;
        }
        println!("  {} handle={:X} graphic_data.len={}", e.dxf_class, e.handle, e.graphic_data.len());
        for t in &gtexts {
            println!("    g38 ({:.0},{:.0}) h={:.1} {q}", t.x, t.y, t.height, q = t.text);
        }
        for t in &vtexts {
            println!("    v9  ({:.0},{:.0}) h={:.1} {q}", t.x, t.y, t.height, q = t.text);
        }
    }

    // 图5-8 范围内所有文字（标准 Text/MText），找字高异常的
    println!("\n=== 图5-8 范围内文字（Text/MText）===");
    let (fx0, fx1) = (-1976.0, 295128.0);
    let mut tall: Vec<(String, f64, f64, f64, String)> = Vec::new();
    for e in d.model.iter() {
        let b = cadcraft_doc::entity_bounds(&d, e, 0);
        if b.max.x < fx0 || b.min.x > fx1 {
            continue;
        }
        match &e.kind {
            cadcraft_doc::EntityKind::Text(t) => tall.push((format!("Text"), t.insert.x, t.insert.y, t.height, t.value.clone())),
            cadcraft_doc::EntityKind::MText(m) => tall.push((format!("MText"), m.insert.x, m.insert.y, m.height, m.contents.clone())),
            _ => {}
        }
    }
    tall.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    println!("文字总数 {}，字高最大的前 15：", tall.len());
    for (kind, x, y, h, v) in tall.iter().take(15) {
        let v: String = v.chars().take(20).collect();
        println!("  {kind} ({x:.0},{y:.0}) 字高={h:.1} {v:?}");
    }
    println!("字高 >1000 的：{} 个", tall.iter().filter(|t| t.3 > 1000.0).count());
    println!("字高 <10 的（异常小）：{} 个", tall.iter().filter(|t| t.3 < 10.0).count());
    for (kind, x, y, h, v) in tall.iter().filter(|t| t.3 < 10.0).take(10) {
        let v: String = v.chars().take(30).collect();
        println!("  {kind} ({x:.0},{y:.0}) 字高={h:.3} {v:?}");
    }
    // annotative 文字：anno_scales 非空的文字，它们的字高会被 anno_scaled 缩放
    println!("=== 图5-8 范围内 annotative 文字 ===");
    let mut ann_count = 0usize;
    for e in d.model.iter() {
        let b = cadcraft_doc::entity_bounds(&d, e, 0);
        if b.max.x < -1976.0 || b.min.x > 295128.0 {
            continue;
        }
        let is_ann = !e.common.anno_scales.is_empty();
        if !is_ann {
            continue;
        }
        let (h, v) = match &e.kind {
            cadcraft_doc::EntityKind::Text(t) => (t.height, t.value.clone()),
            cadcraft_doc::EntityKind::MText(t) => (t.height, t.contents.clone()),
            _ => continue,
        };
        let v: String = v.chars().take(20).collect();
        let scales: Vec<String> = e.common.anno_scales.iter().map(|s| format!("{}={}", s.name, s.factor())).collect();
        println!("  handle={} 字高={h:.2} anno_scales={:?} {v:?}", e.handle.hex(), scales);
        ann_count += 1;
        if ann_count >= 15 {
            break;
        }
    }
    println!("（annotative 文字前 15，共至少 {ann_count} 个）");

    // A2P/A3P 图框块（Block Reference），按 X 排序
    println!("\n=== 图框块（Insert/Block Reference）===");
    let mut inserts: Vec<(String, f64, f64, f64, f64)> = Vec::new();
    for e in d.model.iter() {
        if let cadcraft_doc::EntityKind::Insert(ins) = &e.kind {
            let b = cadcraft_doc::entity_bounds(&d, e, 0);
            if b.max.x - b.min.x > 10000.0 || b.max.y - b.min.y > 10000.0 {
                inserts.push((ins.block.clone(), b.min.x, b.min.y, b.max.x, b.max.y));
            }
        }
    }
    inserts.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for (i, (name, x0, y0, x1, y1)) in inserts.iter().enumerate() {
        println!("  [{}] {}: ({:.0},{:.0}) -> ({:.0},{:.0}) 尺寸({:.0}x{:.0})", i, name, x0, y0, x1, y1, x1-x0, y1-y0);
    }

    // 引注实体（MULTILEADER）的图元结构 + text 流
    println!("\n=== 引注实体（MULTILEADER）诊断 ===");
    let mut mshown = 0usize;
    for e in &ta {
        let up = e.dxf_class.to_ascii_uppercase();
        if !up.contains("MULTILEADER") && !up.contains("LEADER") {
            continue;
        }
        println!("  {} handle={:X} graphic_data.len={}", e.dxf_class, e.handle, e.graphic_data.len());
        // graphic records 类型分布
        dump_records(&e.graphic_data);
        // text 流字段
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("    fixed[{}]: {:?}", f.fixed_fields.len(), f.fixed_fields);
            println!("    named[{}]: {:?}", f.named_fields.len(), f.named_fields);
            println!("    tail[{}]: {:?}", f.tail_fields.len(), f.tail_fields);
        }
        mshown += 1;
        if mshown >= 3 {
            break;
        }
    }

    // cn:TDb*（真正格式）实体的文字提取：字高 + 坐标 + 内容
    println!("\n=== cn:TDb* 实体文字（extract_text_v9）===");
    let mut shown = 0usize;
    for e in &ta {
        if !e.dxf_class.starts_with("cn:TDb") {
            continue;
        }
        let glen = e.graphic_data.len();
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        if texts.is_empty() && glen <= 8 {
            continue;
        }
        println!("  {} handle={:X} graphic_data.len={glen}", e.dxf_class, e.handle);
        for t in &texts {
            println!("    v9: ({:.0},{:.0}) h={:.2} {q}", t.x, t.y, t.height, q = t.text);
        }
        let gtexts = extract_text_entities(&e.graphic_data);
        for t in &gtexts {
            println!("    g38: ({:.0},{:.0}) h={:.1} {q}", t.x, t.y, t.height, q = t.text);
        }
        shown += 1;
        if shown >= 12 {
            break;
        }
    }
}
