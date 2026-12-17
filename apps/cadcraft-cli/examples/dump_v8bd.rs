//! 从 bit92 起连续读 BD double，打印值+位置，看墙起终点布局。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if e.handle != 0x59E { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(92);
        for i in 0..16 {
            let pos = br.position_in_bits();
            let v = br.read_bit_double();
            println!("  BD[{}] @{} = {:.6}", i, pos, v);
        }
        break;
    }
}
