use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_field_v9, decrypt_field_dynamic, extract_position_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut col=0; let mut axis=0;
    for e in &ta {
        let is_col = e.dxf_class=="TCH_COLUMN" && col<1;
        let is_axis = e.dxf_class=="TCH_AXIS_LABEL" && axis<1;
        if !is_col && !is_axis { continue; }
        if is_col { col+=1; println!("===== COLUMN {:X} =====", e.handle); } else { axis+=1; println!("===== AXIS {:X} =====", e.handle); }
        if let Some((x,y,z)) = extract_position_v9(&e.raw_data) { println!("  extract_position_v9=({:.1},{:.1},{:.1})", x,y,z); } else { println!("  extract_position_v9=None"); }
        let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        let strings = parse_text_strings(&t);
        println!("  {} 个字符串:", strings.len());
        for (i,s) in strings.iter().enumerate() {
            let units: Vec<u16> = s.encode_utf16().collect();
            if units.is_empty() || units.iter().any(|&u| u < 0xD0 || u > 0x1B2) { continue; }
            let v9 = decrypt_field_v9(&units);
            let dy = decrypt_field_dynamic(&units);
            println!("    [{}] v9={:?} dyn={:?}", i, String::from_utf8_lossy(&v9), String::from_utf8_lossy(&dy));
        }
    }
}
