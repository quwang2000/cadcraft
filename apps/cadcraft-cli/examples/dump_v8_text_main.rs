//! dump TCH_TEXT 的 main 流（BD double 扫描）+ 版本 byte，找字高/位置/旋转在哪条流。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        if n >= 2 { break; }
        println!("===== TCH_TEXT {:X} raw={}B =====", e.handle, e.raw_data.len());
        // text 边界
        let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let _ = br.read_bit();
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 {
            length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff;
            let hi = br.read_raw_ushort() as i64; str_size += (hi & 0xffff) << 15;
        }
        let text_start = length - str_size;
        println!("  main流 0..{}bit ({}B)", text_start, text_start/8);
        // 版本 byte
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let ot = br.read_object_type();
        let ver = br.read_byte();
        println!("  ot={} ver={}", ot, ver);
        // main 流原始 hex
        let hex: String = e.raw_data[..(text_start/8).min(64) as usize].iter().map(|x| format!("{:02x}", x)).collect();
        println!("  main流 hex: {}", hex);
        // 扫描 BD double（从 bit 0 逐 bit），收集有限值
        let mut hits: Vec<(i64, f64)> = Vec::new();
        for i in 0..text_start {
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(i);
            let v = br2.read_bit_double();
            if v.is_finite() && v.abs() > 0.05 && v.abs() < 1e6 {
                hits.push((i, v));
            }
        }
        // 去重（相邻 bit 同一值）
        println!("  main流 候选 BD double（>0.05, <1e6）:");
        let mut last = -64i64;
        for (i, v) in &hits {
            if *i - last < 40 { continue; }
            last = *i;
            println!("    @bit{} = {:.4}", i, v);
        }
        n += 1;
    }
}
