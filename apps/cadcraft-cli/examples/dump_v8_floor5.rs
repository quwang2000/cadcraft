use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_APRON".to_string());
    let handle: u64 = env::args().nth(3).and_then(|s| u64::from_str_radix(&s,16).ok()).unwrap_or(0);
    let start: i64 = env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(500);
    let end: i64 = env::args().nth(5).and_then(|s| s.parse().ok()).unwrap_or(3000);
    for e in &ta {
        if e.dxf_class != class || (handle != 0 && e.handle != handle) { continue; }
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== {} {:X} main={}bit 扫描[{start}..{end}) ===", class, e.handle, total);
        let coord = |v: f64| v.is_finite() && v.abs() > 50.0 && v.abs() < 1e7;
        let elev = |v: f64| v.is_finite() && v.abs() < 10000.0;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = start;
        let mut hits = 0;
        while i < (end.min(total - 200)) && hits < 20 {
            br.set_position_in_bits(i);
            let a = br.read_bit_double();
            let l1 = br.position_in_bits() - i;
            let b2 = br.read_bit_double();
            let l2 = br.position_in_bits() - i - l1;
            let c2 = br.read_bit_double();
            if coord(a) && coord(b2) && elev(c2) {
                println!("  BD3(XYZ) @bit{i}: X={a:.2} Y={b2:.2} Z={c2:.2}");
                hits += 1;
                i += l1 + l2 + 64;
            } else { i += 1; }
        }
        if handle != 0 { break; }
    }
}
