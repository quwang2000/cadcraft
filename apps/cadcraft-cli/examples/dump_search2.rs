use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;

fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 位置点 double 字节（Frida 实测）
    let targets: [(&str, [u8; 8]); 4] = [
        ("110890.36", 110890.36f64.to_le_bytes()),
        ("17554.10", 17554.10f64.to_le_bytes()),
        ("112159.86", 112159.86f64.to_le_bytes()),
        ("-446.05", (-446.05f64).to_le_bytes()),
    ];
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let mut hits = Vec::new();
        for (name, tb) in &targets {
            for (i, w) in e.raw_data.windows(8).enumerate() {
                if w == tb { hits.push((i, name.clone())); }
            }
        }
        if !hits.is_empty() {
            println!("{:X} {}B: {:?}", e.handle, e.raw_data.len(),
                hits.iter().map(|(i,n)| format!("@{} {}", i, n)).collect::<Vec<_>>());
            shown += 1;
            if shown >= 12 { break; }
        }
    }
    if shown == 0 { println!("无 byte 对齐命中"); }
}
