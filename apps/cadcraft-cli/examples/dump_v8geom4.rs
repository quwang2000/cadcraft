//! 逐 bit 偏移 dump main 流 raw double（IEEE 64-bit），看墙几何的确切 bit 位置。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let total_bits = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let _ = br.read_bit();
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 { length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff; let hi = br.read_raw_ushort() as i64; str_size += (hi&0xffff)<<15; }
        let text_start = length - str_size;
        println!("=== TCH_WALL {:X} main流 0..{}bit ===", e.handle, text_start);
        // 逐 bit 偏移读 raw double，打印有限且非平凡的值
        for i in 0..text_start {
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(i);
            let v = br2.read_raw_double();
            if v.is_finite() && v != 0.0 {
                println!("  raw_double @bit{} = {:.4}", i, v);
            }
        }
        n += 1;
        if n >= 2 { break; }
    }
}
