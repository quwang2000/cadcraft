use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_DRAWINGINDEX" { continue; }
        if n >= 4 { break; }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("=== {} h={:X} ===", e.dxf_class, e.handle);
            println!("  fixed={:?}", f.fixed_fields);
            println!("  named={:?}", f.named_fields);
            println!("  tail={:?}", f.tail_fields);
            n += 1;
        }
    }
}
