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
        if n >= 2 { break; }
        println!("=== TCH_WALL {:X} raw={}B handle_bits={} ===", e.handle, e.raw_data.len(), e.handle_bits);
        // 打印完整 raw_data hex
        for (i, chunk) in e.raw_data.chunks(16).enumerate() {
            println!("  {:04x}: {}", i*16, chunk.iter().map(|x| format!("{:02x}", x)).collect::<Vec<_>>().join(" "));
        }
        // 定位 text 流边界
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
            println!("total_bits={} text_len={}B", total_bits, t.len());
            // 反推 text_start
            let flag_pos = total_bits - 1;
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(flag_pos);
            let flag = br.read_bit();
            let mut length = flag_pos - 16;
            br.set_position_in_bits(length);
            let mut str_size = br.read_raw_ushort() as i64;
            if str_size & 0x8000 != 0 {
                length -= 16;
                br.set_position_in_bits(length);
                str_size &= 0x7fff;
                let hi = br.read_raw_ushort() as i64;
                str_size += (hi & 0xffff) << 15;
            }
            let text_start = length - str_size;
            println!("flag={} str_size={} text_start={}bits = {}B", flag, str_size, text_start, text_start/8);
        }
        n += 1;
    }
}
