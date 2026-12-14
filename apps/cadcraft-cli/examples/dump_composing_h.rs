use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let base = br.position_in_bits();
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== h={:X} ===", e.handle);
        for off in 0..(total-base).min(600) {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if (5..=30).contains(&b) {
                let p1 = br.read_bit_double();
                let p2 = br.read_bit_double();
                let p3 = br.read_bit_double();
                // 只打印 Y(p1) 是「几十米~几百米」的
                if p1.abs() > 5000.0 && p1.abs() < 1e7 {
                    println!("  off={} byte={} -> Y={:.1} Z={:.2} X={:.2}", off, b, p1, p2, p3);
                }
            }
        }
    }
}
