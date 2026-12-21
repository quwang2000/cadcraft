use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let target = env::args().nth(2).unwrap_or_else(|| "6A8".to_string());
    let lo: i64 = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(400);
    let hi: i64 = env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(1000);
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" || format!("{:X}", e.handle) != target { continue; }
        let raw = &e.raw_data;
        println!("=== COLUMN {} 找 (X,Y) 坐标对 bit {}..{} ===", target, lo, hi);
        let raw_at = |bit: i64| -> f64 {
            let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
            r.set_position_in_bits(bit);
            r.read_raw_double()
        };
        let coord = |v: f64| v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7;
        let mut i = lo;
        while i < hi {
            let x = raw_at(i);
            if coord(x) {
                let y = raw_at(i + 64);
                if coord(y) {
                    println!("  bit {}: X={:.1} Y={:.1}", i, x, y);
                    i += 64;
                }
            }
            i += 1;
        }
    }
}
