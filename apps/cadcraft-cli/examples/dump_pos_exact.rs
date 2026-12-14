//! 精确读 main 流：type_code + 版本byte + +0x08/+0x10 double（TEntityBase 固定字段，可能=插入基点绝对坐标）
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
        if !e.dxf_class.eq_ignore_ascii_case("TCH_TEXT") { continue; }
        if n >= 6 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let tc = br.read_object_type();
        let ver = br.read_byte();
        let d08 = br.read_bit_double();
        let d10 = br.read_bit_double();
        let ver2 = br.read_byte();
        let ver3 = br.read_byte();
        let p1 = br.read_bit_double();
        let p2 = br.read_bit_double();
        let p3 = br.read_bit_double();
        println!("h={:X} type={} ver={} +0x08={:.1} +0x10={:.1} ver2={} ver3={} 位置点=({:.1},{:.1},{:.1})",
            e.handle, tc, ver, d08, d10, ver2, ver3, p1, p2, p3);
        n += 1;
    }
}
