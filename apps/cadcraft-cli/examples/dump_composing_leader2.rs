//! 调查做法引注引线：定位版本 byte=16 与基点后，连续读 12 个 raw double（含小值，
//! 不过滤），看引线端点（+0x180/+0x198 Point2d）是否在 main 流、以及编码方式。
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
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        if n >= 4 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let ver_entity = br.read_byte();
        let d08 = br.read_bit_double();
        let d10 = br.read_bit_double();
        let ver_text = br.read_byte();
        let flag = br.read_byte();
        let base = br.position_in_bits();
        println!("=== h={:X} ver_entity={} d08={} d10={} ver_text={} flag={} base={}bit ===",
            e.handle, ver_entity, d08, d10, ver_text, flag, base);
        // 找版本 byte∈5..=30（符号类=16）
        for off in 0..256 {
            br.set_position_in_bits(base + off);
            let v = br.read_byte();
            if !(5..=30).contains(&v) { continue; }
            println!("  [版本byte={} @ base+{}bit]", v, off);
            // 从 byte 后按 raw double 连续读（同 extract_position_v9 的 skip=0 策略）
            for skip in [0i64, 2, 64, 66] {
                br.set_position_in_bits(base + off + 8 + skip);
                let mut vals = Vec::new();
                let start = br.position_in_bits();
                for i in 0..8 {
                    let p = br.position_in_bits();
                    let d = br.read_raw_double();
                    vals.push(format!("[{i}]{}@{p}={:.4}", if d.is_finite() { "" } else { "NAN" }, d));
                }
                println!("    skip={} 从{}bit 连读8 raw double: {}", skip, start, vals.join(" "));
            }
        }
        n += 1;
    }
}
