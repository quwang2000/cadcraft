use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_MTEXT" { continue; }
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits).unwrap();
        println!("=== TCH_MTEXT {:X} ===", e.handle);
        println!("  fixed_fields: {:?}", f.fixed_fields);
        println!("  tail_fields: {:?}", f.tail_fields);
        n += 1;
        if n >= 6 { break; }
    }
}
