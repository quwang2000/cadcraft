use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            println!("text流 {} 字节，按 f64 解析前 64 字节:", t.len());
            for off in (0..t.len().min(64)).step_by(8) {
                if off+8 <= t.len() {
                    let v = f64::from_le_bytes(t[off..off+8].try_into().unwrap());
                    if v.is_finite() && v.abs() > 1.0 {
                        println!("  +0x{:02x} = {:.3}", off, v);
                    }
                }
            }
            // 也看前 32 字节 hex
            println!("  前32字节hex: {:02x?}", &t[..t.len().min(32)]);
        }
        n += 1;
    }
}
