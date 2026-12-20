//! dump TCH_COMPOSING 的 main 流坐标：定位圆点 PointA（版本 byte 扫描 raw double），再从
//! 其后逐 64bit 读 raw double 找 PointB（文字块中心，应在圆点上方 Y 更大）。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        if n >= 4 { break; }
        let r = &e.raw_data;
        let handle_bits = e.handle_bits;
        let total_bits = (r.len() as i64) * 8 - handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let _f = br.read_bit();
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
        let start_pos = length - str_size; // main 流结束 bit
        let pos = extract_position_v9(r);
        println!("=== h={:X} 圆点={:?} main流[..{}bit] ===", e.handle, pos, start_pos);

        // 定位圆点 bit 位置（同 extract_position_v9 扫描）。
        let mut br2 = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br2.read_object_type();
        let base = br2.position_in_bits();
        let mut pt_bit = None;
        for off in 0..1024 {
            br2.set_position_in_bits(base + off);
            let v = br2.read_byte();
            if !(5..=30).contains(&v) { continue; }
            for skip in [0i64, 2, 64, 66] {
                let bp = base + off + 8 + skip;
                br2.set_position_in_bits(bp);
                let a = br2.read_raw_double();
                let b = br2.read_raw_double();
                if a.is_finite() && b.is_finite() && a.abs() > 2000.0 && b.abs() > 2000.0
                    && a.abs() < 1e7 && b.abs() < 1e7 {
                    pt_bit = Some(bp);
                    break;
                }
            }
            if pt_bit.is_some() { break; }
        }
        let Some(pbit) = pt_bit else { println!("  (无圆点)"); n += 1; continue; };
        println!("  圆点 bit={}", pbit);

        // 从 base 逐 8bit 读 raw double，dump main 流所有坐标量级值（>2000 且 <1e7）。
        let mut br3 = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut bit = base;
        while bit + 64 <= start_pos {
            br3.set_position_in_bits(bit);
            let v = br3.read_raw_double();
            if v.is_finite() && v.abs() > 2000.0 && v.abs() < 1e7 {
                println!("    bit {:>4} double={:.4}", bit, v);
            }
            bit += 8;
        }
        n += 1;
    }
}
