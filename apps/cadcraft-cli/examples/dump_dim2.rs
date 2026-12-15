use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_text_strings, extract_text_stream, decrypt_field_auto, decrypt_field_v8};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.handle == 0x119A2 || e.handle == 0x26A6B) {
        println!("=== {} {:X} ===", e.dxf_class, e.handle);
        if let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let ss = parse_text_strings(&text);
            for (i, s) in ss.iter().enumerate() {
                let units: Vec<u16> = s.encode_utf16().collect();
                let is_cipher = units.len() >= 2 && units.iter().all(|&u| (0x150..=0x1E9).contains(&u) || (0xD0..=0xE9).contains(&u));
                if is_cipher && units.len() >= 2 {
                    let d8 = decrypt_field_v8(&units);
                    let da = decrypt_field_auto(&units);
                    println!("  [{}] len={} 首unit={:x} v8={:?} auto={:?}", i, units.len(), units[0],
                        String::from_utf8_lossy(&d8), String::from_utf8_lossy(&da));
                }
            }
        }
    }
}
