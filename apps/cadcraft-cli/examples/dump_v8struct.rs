//! 结构读 main 流：object_type + TEntityBase(ver=2) + TDbBaseWall(起点/终点/凸度/承重/墙厚)。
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
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let ot = br.read_object_type();
        let v1 = br.read_byte();
        println!("=== WALL {:X} ot={} v1={} @{} ===", e.handle, ot, v1, br.position_in_bits());
        // TEntityBase +0x08 double (version=2 > 1)
        let d8 = br.read_bit_double();
        println!("  TEntityBase +0x08 = {:.4} @{}", d8, br.position_in_bits());
        // TDbBaseWall version byte
        let v2 = br.read_byte();
        println!("  TDbBaseWall ver = {} @{}", v2, br.position_in_bits());
        // 起点 Point3d（3 BD double，试两种顺序）
        let mut ys = Vec::new();
        let mut offs = Vec::new();
        for i in 0..6 {
            offs.push(br.position_in_bits());
            ys.push(br.read_bit_double());
        }
        println!("  起点/终点 6 个 BD double（@offsets {}）: {:?}", offs.iter().map(|o| o.to_string()).collect::<Vec<_>>().join(","), ys.iter().map(|y| format!("{:.2}", y)).collect::<Vec<_>>());
        println!("    => 起点(Y,Z,X)=({:.2},{:.2},{:.2}) 终点=({:.2},{:.2},{:.2})", ys[0], ys[1], ys[2], ys[3], ys[4], ys[5]);
        println!("    => 起点(X,Y,Z)=({:.2},{:.2},{:.2}) 终点=({:.2},{:.2},{:.2})", ys[2], ys[0], ys[1], ys[5], ys[3], ys[4]);
        // 凸度 + 承重 + 墙厚
        let bulge = br.read_bit_double();
        let wt = br.read_byte();
        let lw = br.read_bit_double();
        let rw = br.read_bit_double();
        println!("  凸度={:.4} 承重={} 左墙厚={:.2} 右墙厚={:.2} @{}", bulge, wt, lw, rw, br.position_in_bits());
        n += 1;
        if n >= 3 { break; }
    }
}
