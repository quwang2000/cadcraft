//! 从 bit96 起顺序读墙几何（起点/终点/凸度/高度/墙厚），验证 version=2 明文路径字段序列。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        println!("=== WALL {:X} ===", e.handle);
        // 从 bit96 起，读 12 个 BD double，标注位置
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(96);
        for i in 0..12 {
            let pos = br.position_in_bits();
            let v = br.read_bit_double();
            println!("  BD[{}] @bit{} = {:.4}", i, pos, v);
        }
        // 也读 12 个 raw double（64位 IEEE，无头）从 bit96 起
        let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br2.set_position_in_bits(96);
        for i in 0..6 {
            let pos = br2.position_in_bits();
            let v = br2.read_raw_double();
            println!("  RAW[{}] @bit{} = {:.4}", i, pos, v);
        }
        break;
    }
}
