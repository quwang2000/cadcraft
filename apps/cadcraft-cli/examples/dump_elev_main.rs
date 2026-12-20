//! dump TCH_ELEVATION 的 main 流：先定位顶点（版本 byte 扫描），再从其 bit 位置逐 64bit
//! 读 raw double，找顶点之后的第二个坐标（文字位置，"标高注释在右侧"应在顶点右侧）。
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
        if !e.dxf_class.eq_ignore_ascii_case("TCH_ELEVATION") { continue; }
        if n >= 6 { break; }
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
        println!("=== h={:X} 顶点={:?} main流[..{}bit] ===", e.handle, pos, start_pos);

        // 定位顶点：扫描版本 byte(5..=30)，版本<17 读 raw double(Y,X)。
        let mut br2 = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br2.read_object_type();
        let base = br2.position_in_bits();
        let mut vertex_bit = None;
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
                    vertex_bit = Some(bp);
                    break;
                }
            }
            if vertex_bit.is_some() { break; }
        }
        let Some(vbit) = vertex_bit else { println!("  (无顶点)"); n += 1; continue; };
        println!("  顶点 bit={} (Y={},X={})", vbit, pos.unwrap().1, pos.unwrap().0);

        // 从顶点 bit 之后，每 64bit 读 raw double，列出合理值（含坐标 + 小字段值）。
        let mut br3 = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut bit = vbit + 128; // 跳过顶点 (Y,X) 两个 double
        let mut idx = 0;
        while bit + 64 <= start_pos && idx < 40 {
            br3.set_position_in_bits(bit);
            let v = br3.read_raw_double();
            if v.is_finite() && v.abs() > 0.01 && v.abs() < 1e8 {
                println!("    +{}bit ({:>4}) double={:.6}", bit - vbit, bit, v);
            }
            bit += 64;
            idx += 1;
        }
        n += 1;
    }
}
