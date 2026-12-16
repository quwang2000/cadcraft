//! 调查做法引注(TCH_COMPOSING)的引线几何：确定 main 流边界，dump main 流全部
//! raw double（8 字节对齐）与 BD double，找引线端点坐标（绝对 mm 或相对偏移）。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, extract_text_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn f64_at(b: &[u8], o: usize) -> f64 {
    if o + 8 > b.len() { return f64::NAN; }
    f64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        if n >= 4 { break; }
        let r = &e.raw_data;
        let handle_bits = e.handle_bits;
        let total_bits = (r.len() as i64) * 8 - handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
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
        let start_pos = length - str_size; // main 流结束 / text 流开始
        let pos = extract_position_v9(r);
        let texts = extract_text_v9(r, handle_bits, &e.dxf_class);
        let t0 = texts.first().map(|t| (t.x, t.y));
        println!("=== h={:X} raw={}B handle_bits={} main流[type..{}bit={}B] str_size={} flag={} ===",
            e.handle, r.len(), handle_bits, start_pos, start_pos / 8, str_size, flag);
        println!("    位置点(extract_position_v9)={:?} text[0]={:?}", pos, t0);
        // main 流 raw double（每 8 字节边界）
        let mut raw_hits = Vec::new();
        let mut br2 = DwgBitReader::new(r.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br2.read_object_type();
        let base = br2.position_in_bits();
        let base_byte = ((base + 7) / 8) as usize;
        let end_byte = (start_pos / 8) as usize;
        for o in base_byte..end_byte.saturating_sub(8).min(r.len()) {
            let v = f64_at(r, o);
            if v.is_finite() && v.abs() > 0.5 {
                raw_hits.push((o, v));
            }
        }
        println!("    main流 raw double (byte偏移 -> 值):");
        for (o, v) in raw_hits {
            println!("      byte {} -> {:.4}", o, v);
        }
        // tail/text 流 raw double
        let mut tail_hits = Vec::new();
        let tail_start = ((start_pos + 7) / 8) as usize;
        for o in tail_start..r.len().saturating_sub(8) {
            let v = f64_at(r, o);
            if v.is_finite() && v.abs() > 0.5 {
                tail_hits.push((o, v));
            }
        }
        println!("    tail流 raw double (byte偏移 -> 值):");
        for (o, v) in tail_hits {
            println!("      byte {} -> {:.4}", o, v);
        }
        n += 1;
    }
}
