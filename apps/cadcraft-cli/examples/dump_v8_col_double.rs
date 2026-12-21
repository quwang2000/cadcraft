use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let target = env::args().nth(2).unwrap_or_else(|| "5EC".to_string());
    let start: i64 = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(384);
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" || format!("{:X}", e.handle) != target { continue; }
        let raw = &e.raw_data;
        println!("=== COLUMN {} (bit {} 起 raw double 序列) ===", target, start);
        let raw_at = |bit: i64| -> f64 {
            let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
            r.set_position_in_bits(bit);
            r.read_raw_double()
        };
        for k in 0..20 {
            let bit = start + k * 64;
            let v = raw_at(bit);
            if v.is_finite() {
                println!("  bit {:4}: {:14.2}  raw={:016X}", bit, v, v.to_bits());
            }
        }
    }
}
