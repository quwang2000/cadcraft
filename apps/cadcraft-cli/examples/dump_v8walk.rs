//! 顺序走 TCH_WALL main 流：dump 原始字节 hex + 从 bit18 起读 BD double / byte，
//! 定位墙几何（起终点/高度）确切位置与编码。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        let total_bits = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let _ = br.read_bit();
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 {
            length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff;
            let hi = br.read_raw_ushort() as i64; str_size += (hi & 0xffff) << 15;
        }
        let text_start = length - str_size;
        println!("=== TCH_WALL {:X} raw={}B handle_bits={} main流 0..{}bit ({}B) ===",
            e.handle, e.raw_data.len(), e.handle_bits, text_start, text_start/8);
        // 主流的原始字节 hex
        let main_bytes = (text_start / 8) as usize;
        let hex: String = e.raw_data[..main_bytes.min(128)].iter().map(|x| format!("{:02x}", x)).collect();
        println!("  main流前{}B hex: {}", main_bytes.min(128), hex);

        // 从 bit18 起顺序读（object_type 2bit 前缀 + version byte）
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let ot = br.read_object_type();
        println!("  object_type = {} (0x{:X}) @ bit {}", ot, ot, br.position_in_bits());
        let ver = br.read_byte();
        println!("  version byte = {} @ bit {}", ver, br.position_in_bits() - 8);
        // 顺序读前 20 个 BD double
        for i in 0..20 {
            let pos = br.position_in_bits();
            if pos >= text_start { break; }
            let v = br.read_bit_double();
            println!("    BD[{}] @bit{} = {:.6}", i, pos, v);
        }
        n += 1;
    }
}
