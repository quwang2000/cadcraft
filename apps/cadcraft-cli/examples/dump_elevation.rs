//! 诊断：dump TCH_ELEVATION 标高符号的字段（fixed/named/tail），找引线坐标和方向。
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_ELEVATION" && e.dxf_class != "cn:TDbSymbElevation" {
            continue;
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("{} h={:X}", e.dxf_class, e.handle);
            println!("  fixed={:?}", f.fixed_fields);
            println!("  named={:?}", f.named_fields);
            println!("  tail={:?}", f.tail_fields);
        }
    }
}
