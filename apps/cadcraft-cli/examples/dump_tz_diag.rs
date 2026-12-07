//! 诊断：dump 图纸所有天正实体的 dxf_class 统计 + TCH_SHEET/TCH_TEXT 的字段与坐标。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_diag -- <图纸.dwg> [cls过滤]
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{
    extract_position_v9, extract_text_v9, parse_tianzheng_fields_v9, read_tianzheng,
};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let cls_filter = env::args().nth(2).unwrap_or_default();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).unwrap();
    println!("=== CANNOSCALE = {}  factor = {} ===", d.header.str("CANNOSCALE", "?"), d.current_anno_scale().factor());

    // 1. 类型统计
    let mut stat: std::collections::BTreeMap<String, usize> = Default::default();
    for e in &ta {
        *stat.entry(e.dxf_class.clone()).or_default() += 1;
    }
    println!("=== 天正实体类型统计（{} 个）===", ta.len());
    for (k, v) in stat.iter().filter(|(_, v)| **v >= 2) {
        println!("  {} : {}", k, v);
    }

    // 2. 逐个 dump 目标实体的字段
    let upf = cls_filter.to_ascii_uppercase();
    println!("\n=== 字段 dump（{}）===", if upf.is_empty() { "全部" } else { &upf });
    let mut shown = 0;
    for e in &ta {
        let up = e.dxf_class.to_ascii_uppercase();
        if !upf.is_empty() && up != upf {
            continue;
        }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else {
            continue;
        };
        let pos = extract_position_v9(&e.raw_data);
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        println!(
            "\n[{}] {:X}  位置点={:?}",
            e.dxf_class,
            e.handle,
            pos.map(|(x, y, z)| format!("({:.1},{:.1},{:.1})", x, y, z))
        );
        println!(
            "  fixed[0..] = {:?}",
            f.fixed_fields.iter().take(6).collect::<Vec<_>>()
        );
        let tail_big: Vec<String> = f
            .tail_fields
            .iter()
            .map(|s| {
                if let Ok(v) = s.parse::<f64>() {
                    if v.abs() > 1e14 {
                        format!("{}(÷2^39={:.0})", s, v / 549_755_813_888.0)
                    } else {
                        s.clone()
                    }
                } else {
                    s.clone()
                }
            })
            .collect();
        println!("  tail[0..] = {:?}", tail_big);
        println!(
            "  named(非T20) = {:?}",
            f.named_fields
                .iter()
                .filter(|(n, _)| !n.starts_with("T20") && !n.starts_with("TDBX"))
                .take(40)
                .collect::<Vec<_>>()
        );
        for t in texts.iter().take(6) {
            println!(
                "  →text ({:.1},{:.1}) h={:.1} rot={:.2} {:?}",
                t.x,
                t.y,
                t.height,
                t.rotation,
                t.text.chars().take(20).collect::<String>()
            );
        }
        shown += 1;
        if shown >= 30 {
            break;
        }
    }
}
