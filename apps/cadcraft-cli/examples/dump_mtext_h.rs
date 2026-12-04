//! dump extract_text_v9 的 TCH_MTEXT/TCH_TEXT 文字（坐标 + 字高 + 旋转）。
//! 用法：cargo run -p cadcraft-cli --example dump_mtext_h -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_text_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_MTEXT" && e.dxf_class != "cn:TDbMText" && e.dxf_class != "TCH_TEXT" {
            continue;
        }
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        for t in texts.iter() {
            let c: String = t.text.chars().take(16).collect();
            println!("{:<12} ({:>6.0},{:>6.0}) h={:>7.2} rot={:>6.3} {c:?}", e.dxf_class, t.x, t.y, t.height, t.rotation);
        }
    }
}
