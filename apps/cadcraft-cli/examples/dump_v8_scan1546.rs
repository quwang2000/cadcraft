//! 扫描全实体：读 version byte + 找 text 流里非已知编码的 code unit（尤其 0x1546/0x1100）。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        // version byte
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ot = br.read_object_type();
        let ver = br.read_byte();
        // 只打印 version < 17 的实体（V8 明文路径）+ 找异常 code unit
        let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        let strings = parse_text_strings(&t);
        let mut anom: Vec<(usize,u16,u16)> = Vec::new(); // (str_idx, unit_pos, unit)
        for (si,s) in strings.iter().enumerate() {
            for (pi,u) in s.encode_utf16().enumerate() {
                // 已知：ASCII(<0x80)、0xD0-0xE9、0x18B-0x1A4、0x199-0x1B2、CJK(>0x4E00)
                let known = u < 0x80 || (0xD0..=0xE9).contains(&u) || (0x18B..=0x1A4).contains(&u)
                    || (0x199..=0x1B2).contains(&u) || u >= 0x2E80;
                if !known {
                    anom.push((si, pi as u16, u));
                    if anom.len() >= 4 { break; }
                }
            }
            if anom.len() >= 4 { break; }
        }
        if !anom.is_empty() || ver < 17 {
            let desc: Vec<String> = anom.iter().map(|(si,pi,u)| format!("str[{}]@{}={:04X}", si, pi, u)).collect();
            println!("{} {:X} ver={} strings={} 异常:{}", e.dxf_class, e.handle, ver, strings.len(), desc.join(" "));
        }
    }
}
