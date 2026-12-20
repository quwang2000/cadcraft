use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(3);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== {} {:X} main={}bit ===", class, e.handle, total);
        let coord = |v: f64| v.is_finite() && v.abs() > 50.0 && v.abs() < 1e7;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        // 扫描 @197 之后，找 byte=10（version）和 byte=0（field_version）位置
        for i in 197..(total-16).min(600) {
            br.set_position_in_bits(i);
            let v = br.read_byte();
            if v == 10 {
                println!("  byte=10 (version?) @bit{i}");
            }
        }
        // 扫描 @197 之后，BD 三元组（流序 Y,Z,X），只要 Y/X 是坐标，Z 任意
        let mut i = 197i64;
        let mut hits = 0;
        while i < total - 200 && hits < 20 {
            br.set_position_in_bits(i);
            let y = br.read_bit_double();
            let l1 = br.position_in_bits() - i;
            let z = br.read_bit_double();
            let l2 = br.position_in_bits() - i - l1;
            let x = br.read_bit_double();
            if coord(y) && coord(x) {
                println!("  BD3(任意Z) @bit{i}: y={y:.2} z={z:.2} x={x:.2}");
                hits += 1;
                i += l1 + l2 + 64;
            } else {
                i += 1;
            }
        }
    }
}
