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
        println!("APRON 69D，扫描 raw double 三元组（X,Y>1000，Z 不限）:");
        let coord = |v: f64| v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0i64;
        let mut hits = 0;
        while i < total - 192 && hits < 25 {
            br.set_position_in_bits(i);
            let x = br.read_raw_double();
            let y = br.read_raw_double();
            let z = br.read_raw_double();
            if coord(x) && coord(y) {
                println!("  raw3 @bit{i}: X={x:.2} Y={y:.2} Z={z:.2}");
                hits += 1;
                i += 192;
            } else { i += 1; }
        }
        break;
    }
}
