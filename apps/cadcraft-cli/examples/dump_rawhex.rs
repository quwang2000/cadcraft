use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut shown = 0;
    for e in &ta {
        if !cls.is_empty() && e.dxf_class != cls { continue; }
        if shown >= 2 { break; }
        shown += 1;
        println!("===== {} {:X} handle_bits={} raw_len={} =====", e.dxf_class, e.handle, e.handle_bits, e.raw_data.len());
        let n = e.raw_data.len().min(64);
        for (i, chunk) in e.raw_data[..n].chunks(16).enumerate() {
            let hex: String = chunk.iter().map(|x| format!("{:02x}", x)).collect();
            println!("  {:04x}: {}", i*16, hex);
        }
    }
}
