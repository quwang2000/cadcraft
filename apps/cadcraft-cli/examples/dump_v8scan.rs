use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn coord_like(v: f64) -> bool {
    v.is_finite() && v.abs() > 100.0 && v.abs() < 1e7
}
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let _ = br.read_bit();
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 { length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff; let hi = br.read_raw_ushort() as i64; str_size += (hi&0xffff)<<15; }
        let text_start = length - str_size;
        println!("=== TCH_WALL {:X} main流 = bits 0..{} ===", e.handle, text_start);
        // 扫描 bit_double（BD）
        println!("--- bit_double 坐标候选（|v|>100 且 <1e7）---");
        let mut prev = -100i64;
        for i in 0..text_start {
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(i);
            let v = br2.read_bit_double();
            if coord_like(v) && i - prev > 8 { println!("  bit_double @bit{} = {:.4}", i, v); prev = i; }
        }
        // 扫描 raw double
        println!("--- raw_double 坐标候选 ---");
        prev = -100;
        for i in 0..text_start {
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(i);
            let v = br2.read_raw_double();
            if coord_like(v) && i - prev > 8 { println!("  raw_double @bit{} = {:.4}", i, v); prev = i; }
        }
        n += 1;
    }
}
