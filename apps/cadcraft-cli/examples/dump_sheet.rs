//! 诊断：dump TCH_SHEET 的 graphic_data 大小 + 表位置 + 文字提取路径。
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::{extract_sheet_position, extract_text_entities, extract_text_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_SHEET" {
            continue;
        }
        println!("TCH_SHEET h={:X}", e.handle);
        println!("  graphic_data 大小={}", e.graphic_data.len());
        println!("  raw_data 大小={}", e.raw_data.len());
        println!("  handle_bits={}", e.handle_bits);
        if let Some((x, y, z)) = extract_sheet_position(&e.raw_data, e.handle_bits) {
            println!("  extract_sheet_position=({:.1},{:.1},{:.1})", x, y, z);
        } else {
            println!("  extract_sheet_position=None");
        }
        let t38 = extract_text_entities(&e.graphic_data);
        let v9 = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        println!("  type38 文字数={}，V9 文字数={}", t38.len(), v9.len());
        for t in v9.iter().take(5) {
            println!("    v9 ({:.1},{:.1}) {:?}", t.x, t.y, t.text);
        }
    }
}
