use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !cls.is_empty() && e.dxf_class.to_ascii_uppercase() != cls.to_ascii_uppercase() { continue; }
        println!("\n[{}] {:X} raw_data={}B handle_bits={}", e.dxf_class, e.handle, e.raw_data.len(), e.handle_bits);
        if let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let ss = parse_text_strings(&text);
            println!("  text 流 {} 个字符串:", ss.len());
            for s in ss.iter().take(30) {
                let disp: String = s.chars().take(40).collect();
                println!("    {:?}", disp);
            }
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  v9 fixed={:?} tail={:?} named={:?}", f.fixed_fields.len(), f.tail_fields.len(), f.named_fields.len());
        }
    }
}
