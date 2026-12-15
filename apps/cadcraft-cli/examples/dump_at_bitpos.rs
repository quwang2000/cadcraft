use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, decrypt_str_auto};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_MTEXT").take(1) {
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let base = br.position_in_bits();
        // 扫描找解密含 ".0" 或 "5" 的密文（filer bitpos 4689 附近，raw_data 偏移未知）
        let total_bits = e.raw_data.len() * 8;
        for off in 0i64..((total_bits as i64) - base).min(20000) {
            br.set_position_in_bits(base + off);
            let s = br.read_variable_text();
            if s.is_empty() || s.len() > 50 { continue; }
            if let Some(plain) = decrypt_str_auto(&s) {
                let h = String::from_utf8_lossy(&plain).into_owned();
                if h.contains(".0") || h == "5" || h.contains("100") {
                    println!("{:X} @{}bit len={} 密文前4unit={:?} 解密={}",
                        e.handle, base+off, s.len(),
                        s.encode_utf16().take(4).collect::<Vec<_>>(), h);
                }
            }
        }
    }
}
