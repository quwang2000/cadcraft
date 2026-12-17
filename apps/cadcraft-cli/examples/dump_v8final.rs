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
        // 从 bit 96 起，按 64-bit raw double 连续读
        for step in [64i64, 66i64] {
            for start in [92i64, 96i64] {
                let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
                br.set_position_in_bits(start);
                print!("  raw step={} start={}: ", step, start);
                for _ in 0..10 {
                    let p = br.position_in_bits();
                    let v = br.read_raw_double();
                    print!("[{:.3}@{}] ", v, p);
                    br.set_position_in_bits(p + step);
                }
                println!();
            }
        }
        n += 1;
    }
}
