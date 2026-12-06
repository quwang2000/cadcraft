use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;

fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 目标 WCS 坐标（Frida 实测的标注文字位置点）
    let targets: [f64; 4] = [40645.72, -7379.81, 112159.86, -446.05];
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        // 在 raw_data 里搜索每个 target 的 double 字节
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
            if shown >= 10 { break; }
        }
    }
    if shown == 0 { println!("无命中"); }
}
