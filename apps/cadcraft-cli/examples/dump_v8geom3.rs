//! 扫描 main 流，找墙几何（起点/终点 Point3d，明文 BD double，流序 Y,Z,X）。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn coord_like(v: f64) -> bool { v.is_finite() && v.abs() > 100.0 && v.abs() < 1e7 }
fn z_like(v: f64) -> bool { v.is_finite() && v.abs() < 10000.0 }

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
        println!("=== TCH_WALL {:X}  main流 0..{}bit ===", e.handle, text_start);
        // 扫描起点 Point3d（Y,Z,X）模式
        for i in 0..text_start {
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(i);
            let y = br2.read_bit_double();
            let z = br2.read_bit_double();
            let x = br2.read_bit_double();
            if coord_like(x) && coord_like(y) && z_like(z) {
                // 继续读终点 + 凸度 + 墙厚
                let ey = br2.read_bit_double();
                let ez = br2.read_bit_double();
                let ex = br2.read_bit_double();
                let bulge = br2.read_bit_double();
                let lw = br2.read_bit_double();
                let rw = br2.read_bit_double();
                if coord_like(ex) && coord_like(ey) && z_like(ez) {
                    println!("  @bit{} 起点(X,Y,Z)=({:.2},{:.2},{:.2}) 终点=({:.2},{:.2},{:.2}) 凸度={:.4} 左厚={:.2} 右厚={:.2}", i, x, y, z, ex, ey, ez, bulge, lw, rw);
                }
            }
        }
        n += 1;
        if n >= 4 { break; }
    }
}
