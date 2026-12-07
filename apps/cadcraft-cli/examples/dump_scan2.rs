use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;

fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // Frida 实测位置点 WCS mm
    let ws: [f64; 6] = [110890.36, 17554.10, 112159.86, -446.05, 40645.72, -7379.81];
    let scales = [1.0f64, 68719476736.0, 549755813888.0]; // 1, 2^36, 2^39
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let mut hits = Vec::new();
        for &w in &ws {
            for &s in &scales {
                let v = w * s;
                let vb = v.to_le_bytes();
                for (i, win) in e.raw_data.windows(8).enumerate() {
                    if win == vb { hits.push((i, w, s, v)); }
                }
            }
        }
        if !hits.is_empty() {
            println!("{:X} {}B: {:?}", e.handle, e.raw_data.len(),
                hits.iter().map(|(i,w,s,v)| format!("@{} {:.1}*{:.0}={:.3e}", i, w, s, v)).collect::<Vec<_>>());
            shown += 1;
            if shown >= 15 { break; }
        }
    }
    if shown == 0 { println!("无命中（raw/2^36/2^39 都搜不到）"); }
}
