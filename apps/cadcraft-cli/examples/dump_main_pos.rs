//! dump TDbSheet main 流里所有「合理 Point3d」候选（|x|>500,|y|>500,|z|<1），
//! 定位表位置 writePoint3d 的精确 bit 位置，对照 Frida 精确值 (-27977.4,-571.4)。
use std::env;
use std::fs;
use std::path::PathBuf;

use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
use cadcraft_dwg::tianzheng::read_tianzheng;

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
        let total_bits = (raw.len() as i64) * 8 - handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        if !br.read_bit() {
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
        let main_bits = length - str_size;
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let base = br.position_in_bits();
        println!("=== TCH_SHEET {:X} main_bits={} base={} ===", e.handle, main_bits, base);
        let mut found = Vec::new();
        for off in 0..main_bits.saturating_sub(base) {
            br.set_position_in_bits(base + off);
            let a = br.read_bit_double();
            let b = br.read_bit_double();
            let c = br.read_bit_double();
            let (x, y, z) = (c, a, b);
            if x.is_finite() && y.is_finite() && z.is_finite()
                && x.abs() > 500.0 && y.abs() > 500.0 && x.abs() < 1e7 && y.abs() < 1e7 && z.abs() < 1.0
            {
                // 去重相邻 off（BD double 位移 1 bit 读到的重复值）
                if found.last().map(|(po, _, _, _)| off - po < 3).unwrap_or(false) {
                    continue;
                }
                found.push((off, x, y, z));
            }
        }
        println!("  候选 Point3d 共 {} 个：", found.len());
        for (off, x, y, z) in found.iter().take(40) {
            println!("    off={} ({:.1}, {:.1}, {:.1})", off, x, y, z);
        }
        println!();
    }
}
