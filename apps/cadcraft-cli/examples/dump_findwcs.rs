use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;

fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // Frida 实测的位置点 X 分量（WCS mm）
    let targets: [f64; 11] = [110890.36, 112159.86, 138697.05, 114077.05, 105457.05,
                              105577.05, 118577.05, -27977.39, -6942.98, -28052.30, -250564.91];
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let mut hits = Vec::new();
        for &t in &targets {
            let tb = t.to_le_bytes();
            for (i, w) in e.raw_data.windows(8).enumerate() {
                if w == tb { hits.push((i, t)); }
            }
        }
        if !hits.is_empty() {
            println!("{:X} {}B 命中: {:?}", e.handle, e.raw_data.len(), hits);
            shown += 1;
            if shown >= 15 { break; }
        }
    }
    if shown == 0 { println!("无命中"); }
}
