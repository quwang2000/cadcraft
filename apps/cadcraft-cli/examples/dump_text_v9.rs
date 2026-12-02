//! 诊断：dump 真正天正格式文字实体的 text 流字段，核对 extract_text_v9 的内容/坐标。
//!
//! 用法：`cargo run -p cadcraft-cli --example dump_text_v9 -- <图纸.dwg> [类名过滤] [数量]`
//! 对每个文字实体 dump：graphic_data 的 type38 文字、text 流全部字符串、parse 分层结果，
//! 以定位「文字内容到底在 proxy graphics 还是 text 流（named_fields/fixed/tail）」。
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{
    decode_coord_mm, dump_main_stream, dump_records, extract_text_entities, extract_text_stream,
    extract_text_v9, parse_text_strings, parse_tianzheng_fields_v9, read_tianzheng,
};

const SCALE: f64 = 68_719_476_736.0; // 2^36

fn is_text(c: &str) -> bool {
    let up = c.to_ascii_uppercase();
    up.contains("TEXT") || up.contains("MTEXT")
}

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let filter = args.next();
    let max: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(6);
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 类分布
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for e in &ta {
        *counts.entry(e.dxf_class.clone()).or_default() += 1;
    }
    println!("=== 天正实体类分布（共 {}） ===", ta.len());
    for (k, v) in &counts {
        println!("  {k}: {v}");
    }

    let mut shown = 0usize;
    for e in &ta {
        if !is_text(&e.dxf_class) {
            continue;
        }
        if let Some(ref f) = filter {
            if !e.dxf_class.to_ascii_uppercase().contains(&f.to_ascii_uppercase()) {
                continue;
            }
        }
        println!("\n=== {} handle={:X} ===", e.dxf_class, e.handle);
        println!("  raw_data.len={} graphic_data.len={}", e.raw_data.len(), e.graphic_data.len());

        // proxy graphics 里的 type38 文字
        let gtexts = extract_text_entities(&e.graphic_data);
        println!("  graphic type38 texts[{}]:", gtexts.len());
        for t in &gtexts {
            println!("    ({:.0},{:.0}) h={:.1} rot={:.3} {q}", t.x, t.y, t.height, t.rotation, q = t.text);
        }
        if e.dxf_class == "cn:TDbMText" {
            println!("  graphic records (cn:TDbMText):");
            dump_records(&e.graphic_data);
            println!("  main 流 (cn:TDbMText):");
            dump_main_stream(&e.raw_data);
        }

        // text 流全部字符串
        let streams = extract_text_stream(&e.raw_data, e.handle_bits)
            .map(|t| parse_text_strings(&t))
            .unwrap_or_default();
        println!("  text 流字符串[{}]:", streams.len());
        for (i, s) in streams.iter().enumerate() {
            let mm = decode_coord_mm(s).map(|m| format!("  mm={m:.2}")).unwrap_or_default();
            println!("    [{i}] {s:?}{mm}");
        }

        // parse 分层
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  fixed[{}]: {:?}", f.fixed_fields.len(), f.fixed_fields);
            println!("  named[{}]: {:?}", f.named_fields.len(), f.named_fields);
            println!("  tail[{}]: {:?}", f.tail_fields.len(), f.tail_fields);
        }
        println!("  extract_text_v9 -> {:?}", extract_text_v9(&e.raw_data, e.handle_bits));

        shown += 1;
        if shown >= max {
            break;
        }
    }
    println!("\n共显示 {shown} 个文字实体");
}
