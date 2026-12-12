//! 直接从 raw_data 按 bit 读 text 流（不经过 extract_text_stream 的 read_byte 8bit 对齐），
//! 对比 extract_text_stream+parse_text_strings 是否错位。
use std::env;
use std::fs;
use std::path::PathBuf;

use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
use cadcraft_dwg::tianzheng::{decrypt_v9_str, read_tianzheng};

fn dec(s: &str) -> String {
    match decrypt_v9_str(s) {
        Some(v) => String::from_utf8_lossy(&v).into_owned(),
        None => format!("<明文:{s}>"),
    }
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_SHEET") {
            continue;
        }
        let raw = &e.raw_data;
        let handle_bits = e.handle_bits;
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        let total_bits = (raw.len() as i64) * 8 - handle_bits;
        let flag_pos = total_bits - 1;
        br.set_position_in_bits(flag_pos);
        if !br.read_bit() {
            println!("no flag");
            continue;
        }
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 {
            length -= 16;
            br.set_position_in_bits(length);
            str_size &= 0x7fff;
            let hi = br.read_raw_ushort() as i64;
            str_size += (hi & 0xffff) << 15;
        }
        let start_pos = length - str_size;
        println!("=== TCH_SHEET {:X} total={} str_size={} start_pos={} start_pos%8={} ===",
            e.handle, total_bits, str_size, start_pos, start_pos % 8);
        br.set_position_in_bits(start_pos);
        // 连续 read_variable_text（bit 精确）
        for i in 0..14 {
            let before = br.position_in_bits();
            let s = br.read_variable_text();
            let after = br.position_in_bits();
            println!("[{i:2}] @{before}..{after} ({:?}) = {}", s.chars().take(24).collect::<String>(), dec(&s));
        }
        println!();
    }
}
