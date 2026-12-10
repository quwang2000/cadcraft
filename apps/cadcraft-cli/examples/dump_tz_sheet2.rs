//! dump TCH_SHEET 完整字段：fixed/named/tail 逐条带索引，大数 ÷2^36 标注 mm。
//! 用于精确分析表格坐标（列宽/行高/表位置在 tail 里的分组）。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_sheet2 -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_sheet_position, parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_SHEET") {
            continue;
        }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else {
            continue;
        };
        println!("=== TCH_SHEET {:X} ===", e.handle);
        println!("  表位置(main流) = {:?}", extract_sheet_position(&e.raw_data, e.handle_bits));
        println!("--- fixed({}) ---", f.fixed_fields.len());
        for (i, s) in f.fixed_fields.iter().enumerate() {
            println!("  fixed[{i}] = {s}");
        }
        println!("--- named({}) ---", f.named_fields.len());
        for (i, (n, v)) in f.named_fields.iter().enumerate() {
            println!("  named[{i}] = {n:?}  (val={v:?})");
        }
        println!("--- tail({}) ---", f.tail_fields.len());
        for (i, s) in f.tail_fields.iter().enumerate() {
            if let Ok(v) = s.parse::<f64>() {
                if v.abs() > 1e14 {
                    println!("  tail[{i}] = {s}   ÷2^36={:.2}mm = {:.4}m", v / 68_719_476_736.0, v / 68_719_476_736.0 / 1000.0);
                } else {
                    println!("  tail[{i}] = {s}");
                }
            } else {
                println!("  tail[{i}] = {s}");
            }
        }
        println!();
    }
}
