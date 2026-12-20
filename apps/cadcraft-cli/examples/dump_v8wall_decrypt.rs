use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_field_v9, decrypt_field_dynamic};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 2 { break; }
        let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        let strings = parse_text_strings(&t);
        println!("===== TCH_WALL {:X} 加密字段解密 =====", e.handle);
        for (i, s) in strings.iter().enumerate() {
            let units: Vec<u16> = s.encode_utf16().collect();
            if units.is_empty() || units.iter().any(|&u| u < 0xD0 || u > 0x1B2) { continue; }
            let v9 = decrypt_field_v9(&units);
            let dy = decrypt_field_dynamic(&units);
            println!("  [{}] v9={:?} dyn={:?}", i, String::from_utf8_lossy(&v9), String::from_utf8_lossy(&dy));
        }
        n += 1;
    }
}
