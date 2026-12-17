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
        if n >= 1 { break; }
        // 在 bit 18 附近读 raw double 和 bit double
        for off in [16i64, 18, 20, 22, 24, 26] {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(off);
            let raw = br.read_raw_double();
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(off);
            let bd = br2.read_bit_double();
            println!("  bit{}: raw_double={:.6}  bit_double={:.6}", off, raw, bd);
        }
        n += 1;
    }
}
