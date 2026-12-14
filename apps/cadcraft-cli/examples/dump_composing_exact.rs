//! 精确读做法引注 main 流：type_code + 版本 + +0x08/+0x10 + 后续，对照 TDbText
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for cls in ["TCH_TEXT", "TCH_COMPOSING"] {
        let mut shown = 0;
        for e in &ta {
            if !e.dxf_class.eq_ignore_ascii_case(cls) { continue; }
            if shown >= 2 { break; }
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            let tc = br.read_object_type();
            let ver = br.read_byte();
            let d08 = br.read_bit_double();
            let d10 = br.read_bit_double();
            let v2 = br.read_byte();
            let v3 = br.read_byte();
            println!("{} h={:X} type={} ver={} +0x08={:.1} +0x10={:.1} v2={} v3={}",
                cls, e.handle, tc, ver, d08, d10, v2, v3);
            // 继续读后续 6 个 double/byte，看结构
            let mut vals = vec![];
            for _ in 0..6 {
                vals.push(format!("{:.1}", br.read_bit_double()));
            }
            println!("  后续6个double: {}", vals.join(" "));
            shown += 1;
        }
    }
}
