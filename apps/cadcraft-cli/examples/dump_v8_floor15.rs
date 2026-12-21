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
        if e.dxf_class != "TCH_APRON" || e.handle != 0x69D { continue; }
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("APRON 69D，扫描 raw double 相对坐标（[-20000,-1000] 或 [0,5000]）:");
        let rel = |v: f64| v.is_finite() && ((v > -20000.0 && v < -1000.0) || (v > 0.0 && v < 5000.0));
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0i64;
        let mut hits = 0;
        while i < total - 64 && hits < 40 {
            br.set_position_in_bits(i);
            let v = br.read_raw_double();
            if rel(v) {
                println!("  raw @bit{i}: {v:.2}");
                hits += 1;
                i += 64;
            } else { i += 1; }
        }
        break;
    }
}
