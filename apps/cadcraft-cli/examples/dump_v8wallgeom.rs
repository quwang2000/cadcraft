//! 扫描 main 流，找墙起点/终点 Point3d（BD double ×3，流序 Y,Z,X）。
//! 判据：|Y|>50 且 |X|>50（几十~几百米 mm），Z≈0（2D 图），且起点后紧跟终点同样满足。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn bd_at(raw: &[u8], bit: i64) -> (f64, i64) {
    let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
    br.set_position_in_bits(bit);
    let v = br.read_bit_double();
    (v, br.position_in_bits() - bit)
}

fn coord(v: f64) -> bool { v.is_finite() && v.abs() > 50.0 && v.abs() < 1e7 }
fn zero(v: f64) -> bool { v.is_finite() && v.abs() < 100.0 }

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
        println!("=== WALL {:X} main 0..{}bit ===", e.handle, text_start);
        // 扫描：起点 (Y,Z,X) + 终点 (Y,Z,X)
        let mut i = 0i64;
        while i < text_start {
            let (y1, l1) = bd_at(&e.raw_data, i);
            let (z1, l2) = bd_at(&e.raw_data, i + l1);
            let (x1, l3) = bd_at(&e.raw_data, i + l1 + l2);
            if coord(y1) && zero(z1) && coord(x1) {
                let p = i + l1 + l2 + l3;
                let (y2, m1) = bd_at(&e.raw_data, p);
                let (z2, m2) = bd_at(&e.raw_data, p + m1);
                let (x2, _) = bd_at(&e.raw_data, p + m1 + m2);
                if coord(y2) && zero(z2) && coord(x2) {
                    println!("  @bit{} 起点(X,Y,Z)=({:.2},{:.2},{:.2}) 终点=({:.2},{:.2},{:.2})", i, x1, y1, z1, x2, y2, z2);
                }
            }
            i += 1;
        }
        n += 1;
        if n >= 2 { break; }
    }
}
