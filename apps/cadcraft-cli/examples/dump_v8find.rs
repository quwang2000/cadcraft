//! 在 main 流逐 bit 读 BD double（read_bit_double），找目标坐标的确切 bit 位置。
//! 目标坐标来自 dump_v8ieee.rs（墙 59E 的起终点/高度/厚度，Frida 或对比得到）。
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
    let targets: [(f64, &str); 6] = [
        (-2081.50, "Y1"),
        (253064.00, "X1"),
        (2070.00, "height"),
        (250.00, "thick"),
        (-1404.55, "Y2"),
        (0.0, "zero"),
    ];
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let ts = text_start(&e.raw_data, e.handle_bits);
        println!("=== WALL {:X} main 0..{}bit ===", e.handle, ts);
        // 逐 bit 读 BD double，命中目标坐标就打印
        for i in 0..ts {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(i);
            let v = br.read_bit_double();
            if v.is_finite() {
                for (tv, name) in &targets {
                    if (v - tv).abs() < 0.01 {
                        println!("  BD double @bit{} = {:.2}  (~{})", i, v, name);
                    }
                }
            }
        }
        n += 1;
        if n >= 2 { break; }
    }
}
