//! dump TCH_COMPOSING 的 text 流分类：fixed_fields / tail_fields（解密后）+ coords_mm，
//! 找引线端点（+0x180/+0x198 Point2d 或大数 ÷2^36 坐标）。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, extract_position_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        if n >= 6 { break; }
        let pos = extract_position_v9(&e.raw_data);
        println!("=== h={:X} 位置点={:?} ===", e.handle, pos);
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  fixed_fields({}):", f.fixed_fields.len());
            for (i, s) in f.fixed_fields.iter().enumerate() {
                println!("    [{i}] {:?}", s);
            }
            println!("  tail_fields({}):", f.tail_fields.len());
            for (i, s) in f.tail_fields.iter().enumerate() {
                println!("    [{i}] {:?}", s);
            }
            let coords = f.coords_mm();
            if !coords.is_empty() {
                println!("  coords_mm({}): {:?}", coords.len(), coords);
            }
            let named: Vec<&str> = f.named_fields.iter().map(|(n, _)| n.as_str()).collect();
            println!("  named_fields: {:?}", named);
        }
        n += 1;
    }
}
