use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let e = ta.iter().find(|e| e.dxf_class == "TCH_MTEXT").unwrap();
    let text = extract_text_stream(&e.raw_data, e.handle_bits).unwrap();
    let strings = parse_text_strings(&text);
    println!("=== TCH_MTEXT {:X} 原始字符串({}串) ===", e.handle, strings.len());
    for (i, s) in strings.iter().enumerate() {
        // 打印每个字符串的 code units（十进制）和内容
        let units: Vec<u16> = s.encode_utf16().collect();
        let preview: String = s.chars().take(20).collect();
        let hex_units: Vec<String> = units.iter().take(16).map(|u| format!("{:04X}", u)).collect();
        println!("  [{}] len={} units={} 内容={:?}", i, units.len(), hex_units.join(" "), preview);
    }
}
