//! 精确 dump 天正实体 text 流每个串的 code unit 数 + 解密字节 + 明文，不截断。
use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{extract_text_stream, parse_text_strings, decrypt_v9_str, read_tianzheng};
fn main() {
    let mut args = env::args(); args.next();
    let path = PathBuf::from(args.next().unwrap());
    let cls: Vec<String> = args.collect();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        if !cls.is_empty() && !cls.iter().any(|c| e.dxf_class.eq_ignore_ascii_case(c)) { continue; }
        let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue };
        let strings = parse_text_strings(&text);
        println!("=== {} {:X} ({}串) ===", e.dxf_class, e.handle, strings.len());
        for (i, s) in strings.iter().enumerate() {
            let units: Vec<u16> = s.encode_utf16().collect();
            match decrypt_v9_str(s) {
                Some(plain) => {
                    let ascii = String::from_utf8_lossy(&plain).into_owned();
                    println!("  [{i:2}] 密{:<3}units 解{:<3}B => {ascii}", units.len(), plain.len());
                }
                None => {
                    let t: String = s.chars().take(40).collect();
                    println!("  [{i:2}] 明文({}units) {t:?}", units.len());
                }
            }
        }
        shown += 1;
        if shown >= 4 { break; }
    }
}
