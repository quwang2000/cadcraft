use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{extract_position_v9, read_tianzheng};
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class == "TCH_ELEVATION" {
            println!("{:X} pos_v9={:?}", e.handle, extract_position_v9(&e.raw_data));
        }
    }
}
