//! 对比各实体的字段版本 byte 和后面的位置 Point3d
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for cls in ["TCH_TEXT", "TCH_COMPOSING", "TCH_ELEVATION", "TCH_ARROW"] {
        let mut shown = 0;
        for e in &ta {
            if !e.dxf_class.eq_ignore_ascii_case(cls) { continue; }
            if shown >= 1 { break; }
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            let _ = br.read_object_type();
            let base = br.position_in_bits();
            let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
            println!("=== {} h={:X} ===", cls, e.handle);
            // 扫描找字段版本 byte（5~30），读后面 3 个 double，找合理坐标
            for off in 0..(total - base).min(2000) {
                br.set_position_in_bits(base + off);
                let b = br.read_byte();
                if (5..=30).contains(&b) {
                    let p1 = br.read_bit_double();
                    let p2 = br.read_bit_double();
                    let p3 = br.read_bit_double();
                    if p1.is_finite() && p2.is_finite() && p3.is_finite()
                        && p1.abs() < 1e7 && p2.abs() < 1e7 && p3.abs() < 1e6
                        && (p1.abs() > 500.0 || p2.abs() > 500.0) {
                        println!("  off={} byte={} -> ({:.1},{:.1},{:.1})", off, b, p1, p2, p3);
                    }
                }
            }
            shown += 1;
        }
    }
}
