use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_DRAWINGINDEX" { continue; }
        if n >= 2 { break; }
        println!("=== {} {:X} pos_v9={:?} ===", e.dxf_class, e.handle, extract_position_v9(&e.raw_data));
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let base = br.position_in_bits();
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        // 扫描字段版本 byte（5..=30），读后面 raw double 对（Y,X）
        for off in 0..(total-base).min(1200) {
            br.set_position_in_bits(base + off);
            let v = br.read_byte();
            if (5..=30).contains(&v) {
                br.set_position_in_bits(base + off + 8);
                let y = br.read_raw_double();
                let x = br.read_raw_double();
                if y.is_finite() && x.is_finite() && y.abs() > 100.0 && x.abs() > 100.0 && y.abs() < 1e7 && x.abs() < 1e7 {
                    println!("  off={} byte={} -> (x={:.1}, y={:.1})", off, v, x, y);
                }
            }
        }
        n += 1;
    }
}
