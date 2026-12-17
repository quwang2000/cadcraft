use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        // 打印 main 流前 200 bit 的二进制（每 8 bit 一组）
        let bits: Vec<u8> = (0..200).map(|_| if br.read_bit() { 1 } else { 0 }).collect();
        for (i, chunk) in bits.chunks(8).enumerate() {
            let s: String = chunk.iter().map(|&b| if b==1 {'1'} else {'0'}).collect();
            println!("  bit{:03}: {} (byte {:02x})", i*8, s, i);
        }
        n += 1;
    }
}
