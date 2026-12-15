//! dump 所有符号类（做法引注/箭头/索引图名/标高等）的 extract_position_v9 位置点。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{extract_position_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !matches!(
            e.dxf_class.as_str(),
            "TCH_ARROW" | "TCH_DRAWINGINDEX" | "TCH_INDEXPOINTER" | "TCH_ELEVATION" | "TCH_MULTILEADER"
        ) {
            continue;
        }
        let pos = extract_position_v9(&e.raw_data);
        println!("{} h={:X} 位置点={:?}", e.dxf_class, e.handle, pos);
    }
}
