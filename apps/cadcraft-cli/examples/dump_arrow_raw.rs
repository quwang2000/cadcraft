//! dump 一个 None 箭头(1A694) 的 raw double 位置候选，理解为什么没定位到。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_ARROW") { continue; }
        if e.handle != 0x1A694 { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let _ver = br.read_byte();
        let _d08 = br.read_bit_double();
        let _d10 = br.read_bit_double();
        let _vt = br.read_byte();
        let _flag = br.read_byte();
        let base = br.position_in_bits();
        println!("=== TCH_ARROW {:X} base={} ===", e.handle, base);
        for off in 0..512 {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if !(5..=30).contains(&b) { continue; }
            // 对每个字段版本候选，读 skip=0/2/64/66 的 raw double 对
            for skip in [0i64, 2, 64, 66] {
                br.set_position_in_bits(base + off + 8 + skip);
                let x = br.read_raw_double();
                let y = br.read_raw_double();
                if x.abs() > 100.0 || y.abs() > 100.0 {
                    println!("  off={} byte={} skip={}: ({:.1},{:.1})", off, b, skip, x, y);
                }
            }
        }
    }
}
