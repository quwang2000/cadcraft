use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 3 { break; }
        // 定位 main 流边界（同 extract_wall_segments_v8）
        let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let _ = br.read_bit();
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 { length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff; str_size += ((br.read_raw_ushort() as i64) & 0xffff) << 15; }
        let text_start = length - str_size;
        // 扫描起点/终点（流序 Y,Z,X），然后 dump 终点之后 12 个 BD double
        let bd = |bit: i64| { let mut r = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032); r.set_position_in_bits(bit); let v = r.read_bit_double(); (v, r.position_in_bits()-bit) };
        let coord = |v: f64| v.is_finite() && v.abs() > 50.0 && v.abs() < 1e7;
        let zero = |v: f64| v.is_finite() && v.abs() < 100.0;
        let mut i = 0i64;
        let mut found = false;
        while i < text_start && !found {
            let (y1,l1) = bd(i); let (z1,l2) = bd(i+l1); let (x1,l3) = bd(i+l1+l2);
            if coord(y1) && zero(z1) && coord(x1) {
                let p = i+l1+l2+l3;
                let (y2,m1) = bd(p); let (z2,m2) = bd(p+m1); let (x2,m3) = bd(p+m1+m2);
                if coord(y2) && zero(z2) && coord(x2) {
                    let after = p+m1+m2+m3;
                    println!("WALL {:X} 起点=({:.1},{:.1}) 终点=({:.1},{:.1}) 终点后@bit{}:", e.handle, x1,y1,x2,y2, after);
                    // 终点之后依次读 BD double，看墙厚(250/120)和墙高(3000)
                    let mut cur = after;
                    for k in 0..12 {
                        let (v, sz) = bd(cur);
                        cur += sz;
                        println!("  [{k}] @bit{} = {:.4}", cur-sz, v);
                    }
                    found = true;
                }
            }
            i += 1;
        }
        n += 1;
    }
}
