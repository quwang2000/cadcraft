use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

/// 扫描 main 流，找「坐标特征」的 BD double 三元组（流序 Y,Z,X：coord(y) && zero(z) && coord(x)），
/// 以及 raw double 二元组（coord(a) && coord(b)）。用墙/文字定位几何在哪，为精确读定标。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let max_ent = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(5);
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != class {
            continue;
        }
        if shown >= max_ent {
            break;
        }
        shown += 1;
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("{} {:X}: raw={}B handle_bits={} main={}bit", class, e.handle, e.raw_data.len(), e.handle_bits, total);

        let coord = |v: f64| v.is_finite() && v.abs() > 50.0 && v.abs() < 1e7;
        let zero = |v: f64| v.is_finite() && v.abs() < 100.0;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);

        // BD double 三元组扫描（流序 Y,Z,X）
        let mut i = 0i64;
        let mut hits = 0;
        while i < total - 100 && hits < 12 {
            br.set_position_in_bits(i);
            let y = br.read_bit_double();
            let z = br.read_bit_double();
            let x = br.read_bit_double();
            if coord(y) && zero(z) && coord(x) {
                println!("  BD3 @bit{i}: (x={x:.2}, y={y:.2}, z={z:.2})");
                hits += 1;
                i += 64; // 跳过这组，继续找下一组
            } else {
                i += 1;
            }
        }

        // raw double 二元组扫描
        let mut j = 0i64;
        let mut hits2 = 0;
        while j < total - 32 && hits2 < 12 {
            br.set_position_in_bits(j);
            let a = br.read_raw_double();
            let b2 = br.read_raw_double();
            if coord(a) && coord(b2) {
                println!("  RD2 @bit{j}: (a={a:.2}, b={b2:.2})");
                hits2 += 1;
                j += 64;
            } else {
                j += 1;
            }
        }
    }
}
