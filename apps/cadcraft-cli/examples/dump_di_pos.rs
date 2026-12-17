//! 验证 extract_position_v9 放宽扫描窗口后能否读到索引图名圆心。
use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, read_entity_scale};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !matches!(e.dxf_class.as_str(), "TCH_DRAWINGINDEX" | "TCH_INDEXPOINTER") { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let scale = read_entity_scale(&e.raw_data, e.handle_bits);
        println!("{} h={:X} 图元比例={} 圆心(extract_position_v9)={:?}", e.dxf_class, e.handle, scale, pos);
        n += 1;
    }
    println!("共 {} 个索引图名/索引指针实体", n);
}
