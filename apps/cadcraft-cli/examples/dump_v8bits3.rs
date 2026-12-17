//! 打印 V8 墙 main 流 bit 80..360 的位 + 字节，用于定位起点 Point3d 编码。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if e.handle != 0x59E { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(80);
        let bits: Vec<u8> = (0..280).map(|_| if br.read_bit() { 1 } else { 0 }).collect();
        for (i, chunk) in bits.chunks(8).enumerate() {
            let s: String = chunk.iter().map(|&b| if b == 1 { '1' } else { '0' }).collect();
            println!("  bit{:03}: {}  (byte {:02x})", 80 + i * 8, s, (80 + i * 8) / 8);
        }
        // 也按字节（非对齐）读 raw double，从 bit 84 起每 2 bit
        for start in [84i64, 86, 88, 90, 92, 94, 96, 98, 100] {
            let mut br2 = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br2.set_position_in_bits(start);
            let rd = br2.read_raw_double();
            if rd.is_finite() && rd.abs() > 1.0 {
                println!("  raw_double @bit{} = {:.4}", start, rd);
            }
        }
        break;
    }
}
