//! 扫描 TDbText main 流所有 BD double，找「插入基点」绝对坐标（几万~几十万 mm）
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_TEXT") { continue; }
        if n >= 3 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let base = br.position_in_bits();
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== TDbText h={:X} raw={}B ===", e.handle, e.raw_data.len());
        // 扫描 main 流前 2000 bit，找 >1e4 的 BD double（绝对坐标）
        let mut last = -20i64;
        for off in 0..2000.min(total - base) {
            br.set_position_in_bits(base + off);
            let v = br.read_bit_double();
            if v.is_finite() && v.abs() > 10000.0 && (off as i64 - last) > 8 {
                println!("  off={} (byte{}) = {:.1}", off, off/8, v);
                last = off as i64;
            }
        }
        n += 1;
    }
}
