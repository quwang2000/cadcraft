use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let e = ta.iter().find(|e| e.dxf_class == "TCH_DIMENSION2").unwrap();
    let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
    br.read_object_type();
    br.read_byte(); // ver
    br.read_bit_double(); // d08
    br.read_bit_double(); // d10
    let flag = br.read_byte();
    let count = br.read_byte() as usize;
    println!("flag={:#x} count={} @{}bit", flag, count, br.position_in_bits());
    // 试 read_bit_short 读软指针
    let mut total_bits = 0;
    for i in 0..count.min(10) {
        let b0 = br.position_in_bits();
        let h = br.read_bit_short();
        let b1 = br.position_in_bits();
        total_bits += b1 - b0;
        println!("  sp[{}] bit_short={} {}->{} ({}bit)", i, h, b0, b1, b1-b0);
    }
    println!("前{}个软指针共{}bit", count.min(10), total_bits);
    // 也试 read_bit_long
    let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
    br2.read_object_type(); br2.read_byte();
    br2.read_bit_double(); br2.read_bit_double();
    br2.read_byte(); let c2 = br2.read_byte() as usize;
    println!("=== read_bit_long 尝试 ===");
    for i in 0..c2.min(6) {
        let b0 = br2.position_in_bits();
        let h = br2.read_bit_long();
        let b1 = br2.position_in_bits();
        println!("  sp[{}] bit_long={} {}->{} ({}bit)", i, h, b0, b1, b1-b0);
    }
}
