use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.handle != 0x3AAC9 && e.handle != 0x3AAD5 { continue; }
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits).unwrap();
        println!("=== {:X} guid={} assoc={} ===", e.handle, f.guid, f.assoc_guid);
        println!("  fixed_fields: {:?}", f.fixed_fields);
        println!("  named_fields: {:?}", f.named_fields);
        println!("  tail_fields: {:?}", f.tail_fields);
    }
}
