use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_tianzheng_fields, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_ELEVATION" { continue; }
        if n >= 3 { break; }
        let old = extract_text_stream(&e.raw_data, e.handle_bits).map(|t| parse_tianzheng_fields(&t)).unwrap_or_default();
        let v9 = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits).map(|f| f.named_fields).unwrap_or_default();
        println!("{:X} 旧parse_fields={:?}", e.handle, old);
        println!("     v9.named_fields={:?}", v9);
        n += 1;
    }
}
