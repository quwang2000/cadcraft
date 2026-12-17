//! 在 diff 定位的变化区（byte 74 / bit 592 起）按 BD double 顺序读，
//! 找墙起终点坐标（X -30k..200k，Y -12k..60k）。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let walls: Vec<_> = ta.iter().filter(|e| e.dxf_class == "TCH_WALL").collect();
    for e in walls.iter().take(3) {
        println!("=== WALL {:X} ===", e.handle);
        // 从 bit 592（byte 74）起，顺序读 12 个 BD double
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(592);
        for i in 0..12 {
            let pos = br.position_in_bits();
            let v = br.read_bit_double();
            println!("  d[{}] @bit{} = {:.4}", i, pos, v);
        }
    }
}
