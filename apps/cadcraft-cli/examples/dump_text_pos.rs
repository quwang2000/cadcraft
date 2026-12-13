//! 诊断：dump 天正文字坐标（type 38 和 V9 两种路径），对比普通实体坐标定位。
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::{extract_text_entities, extract_text_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        let is_text = e.dxf_class == "TCH_TEXT" || e.dxf_class == "cn:TDbText" || e.dxf_class == "TCH_MTEXT" || e.dxf_class == "cn:TDbMText";
        if !is_text {
            continue;
        }
        let texts = extract_text_entities(&e.graphic_data);
        for t in texts.iter().take(3) {
            println!("{} h={:X} type38 ({:.1},{:.1}) h={:.1} rot={:.3} align={} {:?}", e.dxf_class, e.handle, t.x, t.y, t.height, t.rotation, t.alignment, t.text);
        }
        if texts.is_empty() {
            let v9 = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
            for t in v9.iter().take(3) {
                println!("{} h={:X} v9     ({:.1},{:.1}) h={:.1} rot={:.3} {:?}", e.dxf_class, e.handle, t.x, t.y, t.height, t.rotation, t.text);
            }
        }
    }
}
