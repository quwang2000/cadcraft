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
        println!("=== h={:X} extract={:?}", e.handle, extract_position_v9(&e.raw_data));
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let base = br.position_in_bits();
        println!("base={}", base);
        br.set_position_in_bits(base + 327);
        let b = br.read_byte();
        println!("off=327 byte={} pos_after_byte={}", b, br.position_in_bits());
        let p1 = br.read_bit_double();
        println!("a={p1} pos_after_a={}", br.position_in_bits());
        let p2 = br.read_bit_double();
        let p3 = br.read_bit_double();
        println!("b={p2} c={p3}");
        break;
    }
}
