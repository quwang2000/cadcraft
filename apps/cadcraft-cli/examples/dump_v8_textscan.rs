use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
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
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits);
        let content = f.as_ref().and_then(|f| f.named_fields.iter().rev().find_map(|(n,v)| if n.is_empty()||n.starts_with("T20"){None}else{Some(n.clone())}));
        println!("=== {} {:X} content={:?} main={}bit ===", class, e.handle, content, total);
        let coord = |v: f64| v.is_finite() && v.abs() > 50.0 && v.abs() < 1e7;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        // 扫描 @197 之后的所有 BD double，打印坐标特征值（2 个连续 coord 或 coord+zero 组合）
        let mut i = 197i64;
        let mut last: Vec<(i64, f64)> = Vec::new();
        while i < total - 64 {
            br.set_position_in_bits(i);
            let v = br.read_bit_double();
            let used = br.position_in_bits() - i;
            if coord(v) {
                // 记录，稍后看配对
                last.push((i, v));
            }
            i += used.max(1);
        }
        for w in last.windows(2) {
            let (i0, v0) = w[0];
            let (i1, v1) = w[1];
            if coord(v0) && coord(v1) && (i1 - i0) < 80 {
                println!("  BD 坐标对 @{i0}: {}  @{i1}: {}", v0, v1);
            }
        }
        // 也扫 raw double
        let mut j = 197i64;
        let mut lastr: Vec<(i64, f64)> = Vec::new();
        while j < total - 16 {
            br.set_position_in_bits(j);
            let v = br.read_raw_double();
            if coord(v) { lastr.push((j, v)); }
            j += 1;
        }
        for w in lastr.windows(2) {
            let (i0, v0) = w[0];
            let (i1, v1) = w[1];
            if coord(v0) && coord(v1) && (i1 - i0) <= 64 {
                println!("  RD 坐标对 @{i0}: {}  @{i1}: {}", v0, v1);
            }
        }
    }
}
