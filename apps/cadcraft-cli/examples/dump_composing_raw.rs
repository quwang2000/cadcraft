//! dump TCH_COMPOSING h=3E19 的 raw_data 字节（byte 30..80），
//! 并按 8 字节 LE IEEE double 逐字节偏移解码，找绝对坐标。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

fn f64_at(b: &[u8], o: usize) -> f64 {
    f64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") {
            continue;
        }
        if e.handle != 0x3E19 {
            continue;
        }
        let r = &e.raw_data;
        println!("=== h={:X} raw_data.len={} ===", e.handle, r.len());
        // hex dump bytes 30..80
        for (i, chunk) in r[30..80].chunks(16).enumerate() {
            let hex: String = chunk.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" ");
            println!("  {:3}: {}", 30 + i * 16, hex);
        }
        // 逐字节解码 8 字节 double，找 1e3..1e7
        for o in 0..r.len().saturating_sub(8) {
            let v = f64_at(r, o);
            if v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7 {
                println!("  byte off={} -> {:.4}", o, v);
            }
        }
    }
}
