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
        if n >= 1 { break; }
        // main 流前 600 bit，逐字段解读
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        println!("WALL {:X} raw={}B，main 流前导逐字段:", e.handle, e.raw_data.len());
        let ot = br.read_object_type();
        println!("  object_type = {}（@bit {}）", ot, br.position_in_bits());
        // 逐 byte 读前 20 个 byte，看版本 byte 在哪
        for k in 0..20 {
            let pos = br.position_in_bits();
            let v = br.read_byte();
            println!("  byte[{}] @bit{} = {} (0x{:02x})", k, pos, v, v);
        }
        n += 1;
    }
}
