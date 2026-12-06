use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_str_auto};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        let strings = parse_text_strings(&text);
        println!("=== {} {:X} ({}串) ===", e.dxf_class, e.handle, strings.len());
        for (i, s) in strings.iter().enumerate() {
            let dec = decrypt_str_auto(s).map(|b| String::from_utf8_lossy(&b).into_owned());
            let tag = if s.starts_with('{') { "GUID".to_string() }
                else if dec.is_some() { format!("加密→{:?}", dec.as_ref().unwrap()) }
                else { format!("明文={:?}", s.chars().take(20).collect::<String>()) };
            println!("  [{}] {}", i, tag);
        }
        break;
    }
}
