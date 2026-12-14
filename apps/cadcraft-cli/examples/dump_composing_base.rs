//! 做法引注的「插入基点」绝对坐标：用 extract_sheet_position 机制读 main 流最后一个 Point3d
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{extract_sheet_position, read_tianzheng, extract_text_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        if n >= 5 { break; }
        let base = extract_sheet_position(&e.raw_data, e.handle_bits);
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        let t = texts.first().map(|t| (t.x, t.y, t.text.chars().take(15).collect::<String>()));
        println!("h={:X} 插入基点(最后一个Point3d)={:?} 文字相对坐标={:?}", e.handle, base, t);
        n += 1;
    }
}
