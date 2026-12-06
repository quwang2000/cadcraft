use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let handle = env::args().nth(2).unwrap_or("26A6B".into());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if !format!("{:X}", e.handle).contains(&handle) { continue; }
        println!("===== {} {:X} raw {}B =====", e.dxf_class, e.handle, e.raw_data.len());
        // 位置点 buffer 字节 148 ≈ raw_data 字节 148+1.25 ≈ 149。dump 130..210
        for (i, chunk) in e.raw_data[0..e.raw_data.len().min(128)].chunks(16).enumerate() {
            let hex: String = chunk.iter().map(|x| format!("{:02x}", x)).collect();
            println!("  {:4}: {}", i*16, hex);
        }
        break;
    }
}
