use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_str_auto};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_else(|| "TCH_MTEXT".into());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    for e in ta.iter().filter(|e| e.dxf_class == cls).take(1) {
        let raw = &e.raw_data;
        println!("=== {} {:X} raw={}B handle_bits={} ===", e.dxf_class, e.handle, raw.len(), e.handle_bits);

        // 1) text 流里有没有密文？
        println!("--- text 流（extract_text_stream + parse_text_strings）---");
        if let Some(text) = extract_text_stream(raw, e.handle_bits) {
            let ss = parse_text_strings(&text);
            for (i, s) in ss.iter().enumerate() {
                let units: Vec<u16> = s.encode_utf16().collect();
                let is_cipher = units.iter().all(|&u| (0x190..=0x1E0).contains(&u) || (0xD0..=0xE9).contains(&u));
                let mark = if is_cipher { "  <== 密文!" } else { "" };
                println!("  [{}] len={} units={}{}", i, units.len(),
                    units.iter().take(12).map(|u| format!("{:x}", u)).collect::<Vec<_>>().join(" "), mark);
            }
        } else {
            println!("  (无 text 流)");
        }

        // 2) 扫描 main 流所有 bit 位置，读 inline BS char_count + UTF-16，找密文
        println!("--- 扫描 main 流 inline string（所有 bit 位置）---");
        let total_bits = raw.len() as i64 * 8;
        let mut found = 0;
        for pos in 0..total_bits {
            let mut br = DwgBitReader::new(raw.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(pos);
            let cc = br.read_bit_short();
            if cc <= 0 || cc > 40 { continue; }
            let nb = br.read_bytes(cc as usize * 2);
            if nb.len() != cc as usize * 2 { continue; }
            let units: Vec<u16> = nb.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            // 密文判定：全部落在密文区间，且含 flag=43 标志 0x1b2 或 0x199
            let all_cipher = units.iter().all(|&u| (0x190..=0x1E0).contains(&u) || (0xD0..=0xE9).contains(&u));
            if all_cipher && units.len() >= 6 && (units.contains(&0x1b2) || units.contains(&0x199) || units.contains(&0x1ab)) {
                let s: String = units.iter().map(|&u| char::from_u32(u as u32).unwrap_or('?')).collect();
                let dec = decrypt_str_auto(&s).map(|p| String::from_utf8_lossy(&p).into_owned());
                println!("  bit={} cc={} 解密={:?} units={}", pos, cc, dec,
                    units.iter().map(|u| format!("{:x}", u)).collect::<Vec<_>>().join(" "));
                found += 1;
                if found >= 30 { break; }
            }
        }
        println!("  (找到 {} 处)", found);
    }
}
