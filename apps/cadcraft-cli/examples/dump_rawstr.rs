use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_str_auto};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let e = ta.iter().find(|e| e.dxf_class == "TCH_MTEXT").unwrap();
    let text = extract_text_stream(&e.raw_data, e.handle_bits).unwrap();
    let strings = parse_text_strings(&text);
    println!("=== TCH_MTEXT {:X} 原始字符串({}串) ===", e.handle, strings.len());
    for (i, s) in strings.iter().enumerate() {
        let units: Vec<u16> = s.encode_utf16().collect();
        let preview: String = s.chars().take(12).collect();
        let hex_units: Vec<String> = units.iter().map(|u| format!("{:04X}", u)).collect();
        let dec = decrypt_str_auto(s).map(|p| String::from_utf8_lossy(&p).into_owned());
        println!("  [{}] len={} 解密={:?}", i, units.len(), dec);
        println!("      units={}", hex_units.join(" "));
        let _ = preview;
    }
}
