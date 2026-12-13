//! 扫描 TCH_SHEET main 流的所有 BD double，找列宽/行高（图纸单位，5~80 范围）。
//! 用法：cargo run -p cadcraft-cli --example dump_main_doubles -- <图纸.dwg>
use std::env;
use std::path::PathBuf;

use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_SHEET") {
            continue;
        }
        let raw = &e.raw_data;
        let handle_bits = e.handle_bits;
        let total_bits = (raw.len() as i64) * 8 - handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        if !br.read_bit() { continue; }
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
        let main_bits = length - str_size;
        println!("=== TCH_SHEET {:X} raw={}B main_bits={} str_size={} ===", e.handle, raw.len(), main_bits, str_size);

        // 扫描 main 流（type_code 后），逐个 bit 偏移读 BD double，收集 0.1~200 范围的值
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let base = br.position_in_bits();
        let mut hits: Vec<(i64, f64)> = Vec::new();
        for off in 0..main_bits.saturating_sub(base) {
            br.set_position_in_bits(base + off);
            let v = br.read_bit_double();
            // 列宽 mm 1500~7500、行高 mm 500~1050、字高/行距 图纸单位 0.1~80
            if v.is_finite() && ((v > 1400.0 && v < 8000.0) || (v > 450.0 && v < 1100.0) || (v > 0.1 && v < 80.0)) {
                hits.push((off, v));
            }
        }
        println!("main 流 候选 double（列宽 mm/行高 mm/字高）共 {} 个：", hits.len());
        // 去重：相邻偏移读出的同一值合并（取第一次）
        let mut last = -10i64;
        for (off, v) in hits {
            if off as i64 - last < 4 { continue; } // 跳过同一 double 的相邻 bit 重复
            last = off as i64;
            println!("  off={} (byte {}): {:.4}", off, off / 8, v);
        }
        println!();
    }
}
