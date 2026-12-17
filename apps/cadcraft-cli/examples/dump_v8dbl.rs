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
        if n >= 2 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let ot = br.read_object_type();
        let v = br.read_byte();
        println!("=== TCH_WALL {:X} ot={} ver={} ===", e.handle, ot, v);
        // 从 bit18 起连续读 BD double，打印值+位置
        let mut i = 0;
        while br.position_in_bits() < 1500 {
            let pos = br.position_in_bits();
            let val = br.read_bit_double();
            println!("  d[{}] @{} = {:.4}", i, pos, val);
            i += 1;
            if i > 30 { break; }
        }
        n += 1;
    }
}
