use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.handle == 0x119A2 || e.handle == 0x26A6B) {
        println!("=== {} {:X} ===", e.dxf_class, e.handle);
        // 读字段版本（main 流开头）
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let tc = br.read_object_type();
        let ver_ent = br.read_byte();
        let d08 = br.read_bit_double();
        let d10 = br.read_bit_double();
        let ver_text = br.read_byte();
        let flag = br.read_byte();
        println!("  tc={} ver_ent={} ver_text={} flag={}", tc, ver_ent, ver_text, flag);
        // 扫描字段版本
        let base = br.position_in_bits();
        let mut vers = Vec::new();
        for off in 0..80 {
            br.set_position_in_bits(base + off);
            let v = br.read_byte();
            if (16..=25).contains(&v) { vers.push((off, v)); }
        }
        println!("  字段版本候选(off→v): {:?}", vers.iter().map(|(o,v)| format!("{}:{}",o,v)).collect::<Vec<_>>());
        // text 流密文首 unit 分布
        if let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let ss = parse_text_strings(&text);
            let heads: Vec<String> = ss.iter().filter(|s| !s.is_empty()).map(|s| {
                let u: Vec<u16> = s.encode_utf16().collect();
                format!("{:x}", u[0])
            }).collect();
            println!("  text 流密文首unit: {:?}", heads);
        }
    }
}
