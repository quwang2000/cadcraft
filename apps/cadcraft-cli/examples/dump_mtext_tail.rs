use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_MTEXT" { continue; }
        if n >= 2 { break; }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("=== {} {:X} ===", e.dxf_class, e.handle);
            for (i, s) in f.tail_fields.iter().enumerate() {
                println!("  tail[{}] = {}", i, s);
            }
        }
        n += 1;
    }
}
