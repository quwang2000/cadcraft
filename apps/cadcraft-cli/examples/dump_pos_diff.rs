//! 对比 extract_position_v9 与手动扫描（dump_ver_compare 逻辑）的差异
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{extract_position_v9, read_tianzheng};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        println!("=== h={:X} extract_position_v9 = {:?}", e.handle, extract_position_v9(&e.raw_data));
        // 手动扫描（同 dump_ver_compare）
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let base = br.position_in_bits();
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        for off in 0..(total-base).min(2000) {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if (5..=30).contains(&b) {
                let p1 = br.read_bit_double();
                let p2 = br.read_bit_double();
                let p3 = br.read_bit_double();
                if p1.abs()>5000.0 || p2.abs()>5000.0 || p3.abs()>5000.0 {
                    println!("  手动 off={} byte={} -> ({:.2},{:.2},{:.2}) 重排({:.2},{:.2},{:.2})", off, b, p1,p2,p3, p3,p1,p2);
                }
            }
        }
        break;
    }
}
