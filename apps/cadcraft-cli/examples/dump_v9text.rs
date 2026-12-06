use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        // 只看 V9（guid=89F08ED8）且有 tail 大数的
        if !f.guid.contains("89F08ED8") { continue; }
        let has_big = f.tail_fields.iter().any(|s| s.parse::<f64>().map(|v| v.abs()>1e14).unwrap_or(false));
        if !has_big { continue; }
        println!("TCH_TEXT {:X}: guid={}", e.handle, &f.guid[..16]);
        println!("  fixed = {:?}", f.fixed_fields);
        println!("  tail  = {:?}", f.tail_fields);
        shown += 1; if shown >= 4 { break; }
    }
}
