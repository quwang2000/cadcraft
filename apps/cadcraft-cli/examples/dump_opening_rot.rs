use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_field_v9, extract_position_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_OPENING" { continue; }
        if n >= 8 { break; }
        let pos = extract_position_v9(&e.raw_data);
        let t = extract_text_stream(&e.raw_data, e.handle_bits).unwrap();
        let strings = parse_text_strings(&t);
        // assoc GUID 之后的 tail 字段：宽[13]=tail[1], 高[15]=tail[3], 旋转[16]=tail[4]
        let mut assoc_seen = false;
        let mut tail: Vec<String> = Vec::new();
        for s in &strings {
            if s.starts_with('{') && s.ends_with('}') && !s.contains("89F08ED8") {
                assoc_seen = true; continue;
            }
            let units: Vec<u16> = s.encode_utf16().collect();
            if assoc_seen && units.iter().all(|&u| (0xD0..=0xE9).contains(&u) || (0x152..=0x1B2).contains(&u)) {
                tail.push(String::from_utf8_lossy(&decrypt_field_v9(&units)).into_owned());
            }
        }
        // 类型从 named
        let ty = strings.iter().find(|s| s.contains("窗") || s.contains("门")).cloned().unwrap_or_default();
        println!("OPENING {:X} pos={:?} 类型={:?} 宽tail[1]={:?} 旋转tail[4]={:?}",
            e.handle, pos, ty, tail.get(1), tail.get(4));
        n += 1;
    }
}
