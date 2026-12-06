use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let t1 = (40645.7f64 * 68719476736.0).to_le_bytes();
    let t2 = (-7379.8f64 * 68719476736.0).to_le_bytes();
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !f.guid.contains("89F08ED8") { continue; }
        let x0 = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let mut h1 = None; let mut h2 = None;
        for (i, w) in e.raw_data.windows(8).enumerate() {
            if w == t1 { h1 = Some(i); }
            if w == t2 { h2 = Some(i); }
        }
        if h1.is_some() || h2.is_some() {
            println!("{} {:X} fixed0={:.0} 找到 ×2^36 double: 40645.7@{:?} -7379.8@{:?}", e.dxf_class, e.handle, x0, h1, h2);
        }
    }
}
