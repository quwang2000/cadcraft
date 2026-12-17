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
        let ver = br.read_byte();
        println!("=== WALL {:X} ot={} ver_entity={} @{} ===", e.handle, ot, ver, br.position_in_bits());
        // 尝试多种 header 长度后读 Point3d
        // header: TEntityBase double (BD) + TDbWall version byte
        let d = br.read_bit_double();
        let pos_after_d = br.position_in_bits();
        let v2 = br.read_byte();
        println!("  TEntityBase double={:.4} @{}; TDbWall ver={} @{}", d, pos_after_d, v2, br.position_in_bits());
        // 现在尝试读 2 个 Point3d（3BD）作为起终点
        let p = br.position_in_bits();
        let x1 = br.read_bit_double();
        let y1 = br.read_bit_double();
        let z1 = br.read_bit_double();
        let x2 = br.read_bit_double();
        let y2 = br.read_bit_double();
        let z2 = br.read_bit_double();
        let bulge = br.read_bit_double();
        println!("  起点(X,Y,Z)=({:.2},{:.2},{:.2})  终点=({:.2},{:.2},{:.2})  bulge={:.4}", x1,y1,z1,x2,y2,z2,bulge);
        n += 1;
    }
}
