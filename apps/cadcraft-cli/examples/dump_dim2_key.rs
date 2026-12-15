use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};

fn dec(units: &[u16], key2: u16, key1: u8) -> String {
    let mut out = Vec::new();
    for p in units.chunks(2) {
        if p.len() < 2 { break; }
        let c0 = p[0].wrapping_sub(key2);
        let c1 = p[1].wrapping_sub(key2);
        if c0 >= 26 || c1 >= 26 { continue; }
        out.push(((c0*26+c1) as u8) ^ key1);
    }
    // finish_decrypt_v20
    out.reverse();
    if !out.is_empty() { out.remove(0); }
    if out.len() >= 2 { out.remove(1); }
    String::from_utf8_lossy(&out).into_owned()
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.handle == 0x119A2) {
        println!("=== {} {:X} ===", e.dxf_class, e.handle);
        if let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let ss = parse_text_strings(&text);
            for (i, s) in ss.iter().enumerate() {
                let units: Vec<u16> = s.encode_utf16().collect();
                if units.len() >= 2 && (0x152..=0x1E9).contains(&units[0]) {
                    // 尝试 key2 = flag*7+0x6c（flag=40,41,42,43）+ flag*6+0xda（flag=37,38,39）
                    let d40 = dec(&units, 40*7+0x6c, ((40*13+0xE0)>>8) as u8);
                    let d41 = dec(&units, 41*7+0x6c, ((41*13+0xE0)>>8) as u8);
                    let d42 = dec(&units, 42*7+0x6c, ((42*13+0xE0)>>8) as u8);
                    let d43 = dec(&units, 43*7+0x6c, ((43*13+0xE0)>>8) as u8);
                    println!("  [{}] 首={:x} flag40={:?} flag41={:?} flag42={:?} flag43={:?}", i, units[0], d40, d41, d42, d43);
                }
            }
        }
    }
}
