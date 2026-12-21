use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

// 逐 bit 扫描指定柱子的 raw double 三元组(X,Y,Z 间隔64bit)，找 coord(x)&&coord(y)&&zero(z)。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let target = env::args().nth(2).unwrap_or_else(|| "5EC".to_string());
    let lo: i64 = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(380);
    let hi: i64 = env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(560);
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" || format!("{:X}", e.handle) != target { continue; }
        let raw = &e.raw_data;
        println!("=== COLUMN {} 逐bit扫描 bit {}..{} ===", target, lo, hi);
        let raw_at = |bit: i64| -> f64 {
            let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
            r.set_position_in_bits(bit);
            r.read_raw_double()
        };
        let coord = |v: f64| v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7;
        let zero = |v: f64| v.is_finite() && v.abs() < 100.0;
        for i in lo..hi {
            let x = raw_at(i);
            if coord(x) {
                let y = raw_at(i + 64);
                let z = raw_at(i + 128);
                println!("  bit {}: X={:.1} Y={:.1} Z={:.1}  {}", i, x, y, z,
                    if coord(y) && zero(z) { "✓三元组" } else { "" });
            }
        }
    }
}
