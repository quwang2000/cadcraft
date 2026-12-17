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
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 3 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let ot = br.read_object_type();
        let v1 = br.read_byte();
        println!("=== TCH_WALL {:X} ot={} ver_entity={} @{} ===", e.handle, ot, v1, br.position_in_bits());
        // TEntityBase 版本<=8: 明文 bit_double
        let d1 = br.read_bit_double();
        println!("  TEntityBase double[0x08] = {:.6} @{}", d1, br.position_in_bits());
        // TDbWall 版本 byte
        let v2 = br.read_byte();
        println!("  TDbWall version byte = {} @{}", v2, br.position_in_bits());
        // 墙几何: 起点 Point3d(3 double) + 终点 Point3d(3 double) + bulge
        let mut vals = Vec::new();
        for i in 0..12 {
            let before = br.position_in_bits();
            let v = br.read_bit_double();
            vals.push(v);
            println!("    seq[{}] @{} = {:.4}", i, before, v);
        }
        println!("  起点候选 (X,Y,Z)=(seq0,seq1,seq2)=({:.2},{:.2},{:.2})", vals[0], vals[1], vals[2]);
        println!("  终点候选 (X,Y,Z)=(seq3,seq4,seq5)=({:.2},{:.2},{:.2})", vals[3], vals[4], vals[5]);
        println!("  起点候选 (Y,Z,X)=(seq0,seq1,seq2)=({:.2},{:.2},{:.2})", vals[0], vals[1], vals[2]);
        n += 1;
    }
}
