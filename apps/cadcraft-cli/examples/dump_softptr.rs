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
    br.read_byte(); // ver_entity
    br.read_bit_double(); // d08
    br.read_bit_double(); // d10
    let flag = br.read_byte();
    println!("flag={:#x} @{}bit", flag, br.position_in_bits());
    // 详细看 sp2 的 count + handle
    let count = br.read_byte() as usize;
    println!("count={} @{}bit", count, br.position_in_bits());
    for i in 0..count.min(8) {
        let b0 = br.position_in_bits();
        let h = br.read_handle();
        let b1 = br.position_in_bits();
        println!("  sp2[{}] handle={:#x} {}->{}bit ({}bit)", i, h, b0, b1, b1-b0);
    }
    // 尝试 read_handle_reference 看 form byte 原始值
    println!("=== 原始字节 hex 诊断 ===");
    let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
    br2.read_object_type(); br2.read_byte();
    br2.read_bit_double(); br2.read_bit_double();
    br2.read_byte(); // flag
    let b = br2.position_in_bits();
    // count byte 之后的原始 bit
    br2.read_byte(); // count
    let c = br2.position_in_bits();
    println!("count 后 @{}bit，接下来 32bit 原始读取:", c);
    for _ in 0..4 {
        let v = br2.read_byte();
        println!("  byte=0x{:02x} @{}bit", v, br2.position_in_bits());
    }
}
