use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_COLUMN".to_string());
    let handle: u64 = env::args().nth(3).and_then(|s| u64::from_str_radix(&s,16).ok()).unwrap_or(0x5EC);
    let start: i64 = env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(505);
    for e in &ta {
        if e.dxf_class != class || e.handle != handle { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut p = start;
        println!("{} {:X} 从 @{start} 连续读 raw double:", class, e.handle);
        for k in 0..16 {
            br.set_position_in_bits(p);
            let v = br.read_raw_double();
            println!("  [{k}] @{p}: {v:.2}");
            p += 64;
        }
        break;
    }
}
