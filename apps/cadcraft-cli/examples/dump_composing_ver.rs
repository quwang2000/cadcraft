//! 扫描做法引注 main 流所有 byte，找「字段版本」候选，读后面的 Point3d（插入基点）
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        if n >= 2 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let base = br.position_in_bits();
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== TCH_COMPOSING h={:X} main_bits={} ===", e.handle, total - base);
        // 扫描每个 bit 偏移，读 byte，找值在 5~30 的（字段版本候选），读后面 3 个 double
        for off in 0..(total - base).min(2000) {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if (5..=30).contains(&b) {
                // 读后面的 3 个 double（可能是 Point3d 位置）
                let p1 = br.read_bit_double();
                let p2 = br.read_bit_double();
                let p3 = br.read_bit_double();
                // 找合理坐标（X/Y 几十米~几百米）
                let ok = [p1,p2,p3].iter().all(|v| v.is_finite() && v.abs() < 1e7);
                if ok && ([p1,p2,p3].iter().any(|v| v.abs() > 500.0)) {
                    println!("  off={} byte={} -> ({:.1},{:.1},{:.1})", off, b, p1, p2, p3);
                }
            }
        }
        n += 1;
    }
}
