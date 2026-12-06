use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        // 找 fixed[0] 和 tail 大数，然后 dump raw_data 前 120 字节 hex，找 40645.7/-7379.8 的 double
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        let x0 = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        println!("TCH_TEXT {:X} fixed0={} raw_data={}B", e.handle, x0, e.raw_data.len());
        // 在 raw_data 里搜索 40645.7 和 -7379.8 的 double 字节
        let t1 = 40645.7f64.to_le_bytes();
        let t2 = (-7379.8f64).to_le_bytes();
        for (i, w) in e.raw_data.windows(8).enumerate() {
            if w == t1 { println!("  找到 40645.7 @ byte {}", i); }
            if w == t2 { println!("  找到 -7379.8 @ byte {}", i); }
        }
        // dump 前 90 字节 hex
        let hex: String = e.raw_data[..e.raw_data.len().min(90)].iter().map(|b| format!("{:02x}", b)).collect();
        println!("  hex前90B: {}", hex);
        break;
    }
}
