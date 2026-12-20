use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_field_v9, extract_position_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let targets = ["TCH_SLAB", "TCH_STEP", "TCH_APRON", "TCH_ASCENT", "TCH_BLOCK_INSERT"];
    for e in &ta {
        if !targets.contains(&e.dxf_class.as_str()) { continue; }
        println!("===== {} {:X} =====", e.dxf_class, e.handle);
        if let Some((x,y,z)) = extract_position_v9(&e.raw_data) { println!("  pos=({:.1},{:.1},{:.1})", x,y,z); }
        let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        let strings = parse_text_strings(&t);
        println!("  {} 个字符串:", strings.len());
        for (i,s) in strings.iter().enumerate() {
            let units: Vec<u16> = s.encode_utf16().collect();
            let dec = if !units.is_empty() && units.iter().all(|&u| (0xD0..=0xE9).contains(&u) || (0x152..=0x1B2).contains(&u)) {
                String::from_utf8_lossy(&decrypt_field_v9(&units)).into_owned()
            } else { String::new() };
            if dec.is_empty() { println!("    [{}] {:?}", i, s); }
            else { println!("    [{}] {:?} = {}", i, s, dec); }
        }
        // main 流坐标扫描
        let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos); let _ = br.read_bit();
        let mut length = flag_pos - 16; br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 { length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff; str_size += ((br.read_raw_ushort() as i64)&0xffff)<<15; }
        let text_start = length - str_size;
        let bd = |bit: i64| { let mut r = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032); r.set_position_in_bits(bit); let v = r.read_bit_double(); (v, r.position_in_bits()-bit) };
        let mut i = 0i64; let mut last = -64i64; let mut coords = Vec::new();
        while i < text_start {
            let (v, sz) = bd(i);
            if v.is_finite() && v.abs() > 100.0 && v.abs() < 1e6 && (i - last) >= 40 { coords.push(format!("@{}={:.1}", i, v)); last = i; }
            i += 1;
        }
        println!("  main流坐标: {}", coords.join(" "));
    }
}
