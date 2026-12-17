//! 逐 bit 读 main 流 raw double（64-bit IEEE），打印所有「干净」值（整数或 |v| in [1,1e7]），
//! 按 bit 排序，重建 main 流结构。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn text_start(raw: &[u8], handle_bits: i64) -> i64 {
    let total_bits = (raw.len() as i64) * 8 - handle_bits;
    let flag_pos = total_bits - 1;
    let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
    br.set_position_in_bits(flag_pos);
    let _ = br.read_bit();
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
    length - str_size
}

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let ts = text_start(&e.raw_data, e.handle_bits);
        println!("=== WALL {:X} main 0..{}bit ===", e.handle, ts);
        let mut prev = -100i64;
        for i in 0..ts {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(i);
            let v = br.read_raw_double();
            let clean = v.is_finite() && v != 0.0 && v.abs() >= 0.5 && v.abs() <= 1e9
                && (v.fract().abs() < 1e-3 || v.abs() >= 1000.0);
            if clean && i - prev >= 2 {
                println!("  raw_double @bit{} = {}", i, v);
                prev = i;
            }
        }
        n += 1;
        if n >= 1 { break; }
    }
}
