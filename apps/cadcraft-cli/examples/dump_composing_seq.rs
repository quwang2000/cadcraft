//! 读 byte=16 后连续 10 个 BD double，理解位置点完整结构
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
        // 定位 off=327（byte=16），读后面的 12 个 BD double
        br.set_position_in_bits(base + 327);
        let b = br.read_byte();
        println!("=== h={:X} byte={} pos={} ===", e.handle, b, br.position_in_bits());
        for i in 0..12 {
            let p = br.position_in_bits();
            let v = br.read_bit_double();
            println!("  [{i}] pos={p} -> {v}");
        }
        break;
    }
}
