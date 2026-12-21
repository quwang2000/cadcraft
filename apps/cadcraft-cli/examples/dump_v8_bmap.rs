use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

// B 映射探针：定位 text 流在 raw_data 里的起点 bit(start_pos)，逐串 dump bit 偏移，
// 与 frida 的 bp(+0x1b8) 对齐（GUID 在 bp=777，读后 bp=1395）。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" && e.dxf_class != "TCH_TEXT" { continue; }
        if n >= 2 { break; }
        n += 1;
        let raw = &e.raw_data;
        let hb = e.handle_bits;
        let total_bits = (raw.len() as i64) * 8 - hb;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        let flag = br.read_bit();
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 {
            length -= 16;
            br.set_position_in_bits(length);
            str_size &= 0x7fff;
            str_size += ((br.read_raw_ushort() as i64) & 0xffff) << 15;
        }
        let start_pos = length - str_size;
        println!("=== {} {:X}: raw {}B hb={} total_bits={} flag={} str_size={} start_pos={}",
            e.dxf_class, e.handle, raw.len(), hb, total_bits, flag, str_size, start_pos);

        // 提取 text 流字节 + 逐串 dump（带 bit 偏移）
        let byte_len = (str_size as usize).div_ceil(8);
        br.set_position_in_bits(start_pos);
        let mut text = Vec::with_capacity(byte_len);
        for _ in 0..byte_len { text.push(br.read_byte()); }
        let hex: String = text.iter().take(48).map(|x| format!("{:02x}", x)).collect();
        println!("  text[0..48]={}", hex);

        let mut tr = DwgBitReader::new(text.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0;
        while tr.position_in_bits() < (text.len() as i64) * 8 && i < 20 {
            let tb = tr.position_in_bits();
            let s = tr.read_variable_text();
            if s.is_empty() { break; }
            let raw_bit = start_pos + tb;
            println!("  [{:2}] text_bit={:4} raw_bit={:4} (bp≈{}) len={} {:?}",
                i, tb, raw_bit, 777 + tb, s.chars().count(), s);
            i += 1;
        }
    }
}
