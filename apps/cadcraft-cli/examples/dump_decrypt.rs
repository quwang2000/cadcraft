use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_str_auto};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let e = ta.iter().find(|e| e.dxf_class == "TCH_MTEXT").unwrap();
    let text = extract_text_stream(&e.raw_data, e.handle_bits).unwrap();
    let strings = parse_text_strings(&text);
    println!("=== TCH_MTEXT {:X} ===", e.handle);
    for (i, s) in strings.iter().enumerate() {
        if let Some(plain) = decrypt_str_auto(s) {
            let ascii = String::from_utf8_lossy(&plain).into_owned();
            println!("  [{}] 解密={:?}", i, ascii);
        } else {
            println!("  [{}] 明文={:?}", i, s.chars().take(15).collect::<String>());
        }
    }
}
