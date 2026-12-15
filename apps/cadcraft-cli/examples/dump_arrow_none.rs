//! dump TCH_ARROW 的 TEntityBase 版本 + 字段版本 byte 候选，定位「None」箭头是哪一类变体。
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
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_ARROW") {
            continue;
        }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let ver = br.read_byte();
        let d08 = br.read_bit_double();
        let d10 = br.read_bit_double();
        let vt = br.read_byte();
        let flag = br.read_byte();
        let base = br.position_in_bits();
        // 找字段版本 byte（5..=30）候选
        let mut cands = vec![];
        for off in 0..512 {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if (5..=30).contains(&b) {
                cands.push((off, b));
                if cands.len() >= 8 { break; }
            }
        }
        println!("{:X} ver={} vt={} flag={} 字段版本候选={:?}", e.handle, ver, vt, flag, cands);
    }
}
