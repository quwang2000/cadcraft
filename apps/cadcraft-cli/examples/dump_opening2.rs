use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_polys, extract_opening_poly_v8, extract_position_v9, extract_text_stream, parse_text_strings, decrypt_field_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_OPENING" { continue; }
        if n >= 2 { break; }
        let p1 = extract_polys(&e.graphic_data);
        let p2 = extract_opening_poly_v8(&e.raw_data, e.handle_bits);
        let pos = extract_position_v9(&e.raw_data);
        println!("OPENING {:X}: graphic_data={}B extract_polys={} extract_opening={:?} pos={:?}",
            e.handle, e.graphic_data.len(), p1.len(),
            p2.as_ref().map(|p| p.len()), pos);
        // 看 tail 字段索引（13 和 15）
        let t = extract_text_stream(&e.raw_data, e.handle_bits).unwrap();
        let strings = parse_text_strings(&t);
        let mut tail_idx = 0;
        for (i,s) in strings.iter().enumerate() {
            let units: Vec<u16> = s.encode_utf16().collect();
            if units.iter().all(|&u| (0xD0..=0xE9).contains(&u) || (0x152..=0x1B2).contains(&u)) {
                let dec = String::from_utf8_lossy(&decrypt_field_v9(&units)).into_owned();
                if tail_idx == 13 || tail_idx == 15 { println!("    tail[{}]={:?}", tail_idx, dec); }
                tail_idx += 1;
            }
        }
        n += 1;
    }
}
