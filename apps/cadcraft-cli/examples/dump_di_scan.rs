//! 深度扫描索引图名 main 流，定位「字段版本 byte」与坐标候选，判断放宽窗口是否够。
use std::env; use std::fs; use std::path::PathBuf;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg"));
    let handle = u64::from_str_radix(&env::args().nth(2).expect("handle hex"), 16).expect("handle");
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.handle != handle { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let _ve = br.read_byte();
        let _d08 = br.read_bit_double();
        let _d10 = br.read_bit_double();
        let _vt = br.read_byte();
        let _flag = br.read_byte();
        let base = br.position_in_bits();
        println!("handle={:X} raw_bits={} base={}", e.handle, e.raw_data.len() * 8, base);
        // 扫描版本 byte 候选（5..=30）与随后的 raw double 坐标候选（>2000）
        for off in 0..4096 {
            br.set_position_in_bits(base + off);
            let v = br.read_byte();
            if !(5..=30).contains(&v) { continue; }
            // 试 raw double 读（Y 先 X 后），跳过 0/2/64/66
            for skip in [0i64, 2, 64, 66] {
                br.set_position_in_bits(base + off + 8 + skip);
                if br.position_in_bits() + 128 > (e.raw_data.len() as i64) * 8 { continue; }
                let a = br.read_raw_double();
                let b = br.read_raw_double();
                if a.is_finite() && b.is_finite() {
                    let tag = if a.abs() > 2000.0 && b.abs() > 2000.0 && a.abs() < 1e7 && b.abs() < 1e7 { "  <== 坐标候选" } else { "" };
                    if a.abs() > 100.0 || b.abs() > 100.0 {
                        println!("  off={} v={} skip={} -> Y={:.2} X={:.2}{}", off, v, skip, a, b, tag);
                    }
                }
            }
        }
        break;
    }
}
