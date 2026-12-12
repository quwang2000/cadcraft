//! 验证 TCH_SHEET 表格文字位置：调用 extract_text_v9 输出单元格坐标，
//! 检查「表位置 + 累计列宽/行高」是否合理。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_sheet_pos -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_sheet_position, extract_text_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_SHEET") {
            continue;
        }
        println!("=== TCH_SHEET {:X} ===", e.handle);
        if let Some(pos) = extract_sheet_position(&e.raw_data, e.handle_bits) {
            println!("  表位置 = ({:.1}, {:.1}, {:.1})", pos.0, pos.1, pos.2);
        }
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        println!("  文字数 = {}", texts.len());
        for (i, t) in texts.iter().take(20).enumerate() {
            println!("  [{i:2}] ({:.1}, {:.1}) h={:.2} {:?}", t.x, t.y, t.height, t.text);
        }
        println!();
    }
}
