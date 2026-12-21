use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_STEP".to_string());
    let handle: u64 = env::args().nth(3).and_then(|s| u64::from_str_radix(&s,16).ok()).unwrap_or(0);
    for e in &ta {
        if e.dxf_class != class || (handle != 0 && e.handle != handle) { continue; }
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== {} {:X} main={}bit，扫描 (Y,Z,X) 序 BD 三元组(Z 任意) ===", class, e.handle, total);
        let coord = |v: f64| v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7;
        let zany = |v: f64| v.is_finite() && v.abs() < 10000.0;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0i64;
        let mut hits = 0;
        while i < total - 200 && hits < 15 {
            br.set_position_in_bits(i);
            let y = br.read_bit_double();
            let l1 = br.position_in_bits() - i;
            let z = br.read_bit_double();
            let l2 = br.position_in_bits() - i - l1;
            let x = br.read_bit_double();
            if coord(y) && zany(z) && coord(x) {
                println!("  X={x:.2} Y={y:.2} Z={z:.2} @bit{i}");
                hits += 1;
                i += l1 + l2 + 64;
            } else { i += 1; }
        }
        if handle != 0 { break; }
    }
}
