//! dump TCH_COMPOSING h=3E19 的 main 流 bit 序列（abs bit 320..560），
//! 每 8 bit 一组，标出 abs bit 偏移，供人工核对 Point3d 编码。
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
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") || e.handle != 0x3E19 {
            continue;
        }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let start = 320i64;
        br.set_position_in_bits(start);
        let mut line = String::new();
        for bit in start..560 {
            let b = br.read_bit();
            line.push(if b { '1' } else { '0' });
            if (bit - start + 1) % 8 == 0 {
                println!("abs {:3}..{:3}: {}", bit - 7, bit, line);
                line.clear();
            }
        }
    }
}
