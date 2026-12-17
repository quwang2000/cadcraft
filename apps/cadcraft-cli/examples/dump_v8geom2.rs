use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng};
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
        println!("=== WALL {:X} ===", e.handle);
        // 从 bit 96 开始读 BD double 序列
        for start in [96i64, 92, 84, 100] {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(start);
            print!("  start@bit{}: ", start);
            for _ in 0..8 {
                let pos = br.position_in_bits();
                let v = br.read_bit_double();
                print!("[{:.2}@{}] ", v, pos);
            }
            println!();
        }
        n += 1;
    }
}
