//! dump 墙 main 流 bit 80..160 的原始位，看结构对齐。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        println!("=== WALL {:X} ===", e.handle);
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(80);
        for i in 80..170 {
            let bit = br.read_bit();
            print!("{}", if bit { '1' } else { '0' });
            if (i + 1) % 8 == 0 { print!(" "); }
        }
        println!();
        // 也从 bit 0 开始 dump 前 25 字节的位
        let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        print!("bits 0..: ");
        for i in 0..160 {
            let bit = br2.read_bit();
            print!("{}", if bit { '1' } else { '0' });
            if (i + 1) % 8 == 0 { print!(" "); }
        }
        println!();
        break;
    }
}
