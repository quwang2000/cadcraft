use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let mut br = DwgBitReader::new(t.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            // 连续读 BD double，找坐标
            for i in 0..10 {
                let pos = br.position_in_bits();
                let v = br.read_bit_double();
                if v.is_finite() && v.abs() > 1.0 {
                    println!("  BDdouble[{}] @{}bit = {:.2}", i, pos, v);
                }
            }
        }
        n += 1;
    }
}
