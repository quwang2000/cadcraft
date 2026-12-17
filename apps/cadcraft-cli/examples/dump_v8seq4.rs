//! 用 acadrust DwgObjectReader 正确解析 record（type_code + common entity data），
//! 然后顺序读 TEntityBase(version + fixed) + 墙版本 + 起点/终点 Point3d。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let objects = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, Default::default()).unwrap();
        let (tc, mut rdr) = objects.read_raw_record(&e.raw_data, e.handle_bits).unwrap();
        println!("=== WALL {:X} type_code={} ===", e.handle, tc);
        let common = objects.read_common_entity_data(&mut rdr, tc);
        println!("  common 后 main 位位置 = {} (layer_handle={:X} owner={:X})",
            rdr.main().position_in_bits(), common.layer_handle, common.owner_handle);
        // 现在 main reader 应该在 TEntityBase 开头。顺序读：
        let mut m = rdr.main().clone();
        let v = m.read_byte();
        println!("  TEntityBase version = {}", v);
        let d1 = m.read_bit_double();
        println!("  fixed_double1 = {:.4} @{}", d1, m.position_in_bits());
        let wv = m.read_byte();
        println!("  wall version = {} @{}", wv, m.position_in_bits());
        // 起点 + 终点（各 3 个 BD double，试流序 Y,Z,X）
        let mut read3 = |label: &str, m: &mut acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader| {
            let a = m.read_bit_double();
            let bb = m.read_bit_double();
            let c = m.read_bit_double();
            println!("  {} @{}: (Y,Z,X)=({:.2},{:.2},{:.2}) => (X,Y,Z)=({:.2},{:.2},{:.2})", label, m.position_in_bits(), a, bb, c, c, a, bb);
        };
        read3("起点", &mut m);
        read3("终点", &mut m);
        // 凸度 + 墙高 + 墙厚
        let bulge = m.read_bit_double();
        println!("  凸度={:.4}", bulge);
        let cnt = m.read_bit_long();
        println!("  顶点数={}", cnt);
        let h = m.read_bit_double();
        let lw = m.read_bit_double();
        let rw = m.read_bit_double();
        println!("  墙高={:.2} 左厚={:.2} 右厚={:.2}", h, lw, rw);
        n += 1;
        if n >= 2 { break; }
    }
}
