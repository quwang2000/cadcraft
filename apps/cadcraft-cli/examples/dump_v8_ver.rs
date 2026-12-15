use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.starts_with("TCH") { continue; }
        if n >= 12 { break; }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            let guid0 = f.named_fields.iter().find(|(n,_)| n.starts_with('{')).map(|(n,_)| n.clone()).unwrap_or_default();
            println!("=== {} {:X} guid={} fixed={} tail={} named={} ===", e.dxf_class, e.handle, guid0, f.fixed_fields.len(), f.tail_fields.len(), f.named_fields.len());
            println!("  fixed={:?}", f.fixed_fields.iter().map(|s| s.chars().take(8).collect::<String>()).collect::<Vec<_>>());
            println!("  tail={:?}", f.tail_fields.iter().map(|s| s.chars().take(8).collect::<String>()).collect::<Vec<_>>());
            n += 1;
        }
    }
}
