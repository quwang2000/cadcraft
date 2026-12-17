use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        println!("=== TCH_WALL {:X} raw={}B handle_bits={} ===", e.handle, e.raw_data.len(), e.handle_bits);
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            println!("text流 {} 字节", t.len());
            println!("完整字节 hex:");
            for (i, chunk) in t.chunks(16).enumerate() {
                println!("  {:04x}: {}", i*16, chunk.iter().map(|x| format!("{:02x}", x)).collect::<Vec<_>>().join(" "));
            }
            let ps = parse_text_strings(&t);
            println!("parse_text_strings ({}个):", ps.len());
            for (i, s) in ps.iter().enumerate() {
                println!("  [{}] = {:?}", i, s);
            }
            // 也尝试把 text 流当 UTF-16LE 看 code units（前面字节区域）
            println!("--- text流 UTF-16LE code units（前 64 个 unit）---");
            for i in (0..t.len().min(128)).step_by(2) {
                let u = u16::from_le_bytes([t[i], t[i+1]]);
                println!("  unit[{}] = 0x{:04x}", i/2, u);
            }
        }
        n += 1;
    }
}
