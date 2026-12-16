use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, TianzhengReader};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_ELEVATION" { continue; }
        if n >= 3 { break; }
        println!("=== {} h={:X} ===", e.dxf_class, e.handle);
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  named_full={:?}", f.named_fields);
            println!("  tail={:?}", f.tail_fields);
            let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits);
            if let Some(t) = r.as_mut().and_then(|r| r.read_tdb_text_full("TCH_ELEVATION")) {
                for x in t { println!("  read_tdb_text_full: content={:?} pos=({:.1},{:.1}) h={:.2}", x.content, x.position.0, x.position.1, x.height); }
            }
        }
        n += 1;
    }
}
