use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let t1 = 40645.7f64.to_le_bytes();
    let t2 = (-7379.8f64).to_le_bytes();
    let mut found = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !f.guid.contains("89F08ED8") { continue; }
        let x0 = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let mut hit1 = None; let mut hit2 = None;
        for (i, w) in e.raw_data.windows(8).enumerate() {
            if w == t1 { hit1 = Some(i); }
            if w == t2 { hit2 = Some(i); }
        }
        if hit1.is_some() || hit2.is_some() {
            found += 1;
            println!("{} {:X} fixed0={:.0} 找到 40645.7@{:?} -7379.8@{:?} raw={}B", e.dxf_class, e.handle, x0, hit1, hit2, e.raw_data.len());
            if found >= 5 { break; }
        }
    }
    println!("找到 {} 个含目标坐标的文字", found);
}
