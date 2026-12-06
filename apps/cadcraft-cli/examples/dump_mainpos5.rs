use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !f.guid.contains("89F08ED8") { continue; }
        let x0 = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let y0 = f.tail_fields.iter().filter_map(|s| s.parse::<f64>().ok()).filter(|v| v.abs()>1e14).map(|v| v/549755813888.0).next().unwrap_or(0.0);
        // 读 main 流字段容器（和 dump_main_stream 一样），然后读 raw double 位置点
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let count = br.read_bit_long();
        for i in 0..count {
            let ty = br.read_raw_char();
            match ty {
                0 => { br.read_bit(); }
                1 | 2 => { br.read_raw_char(); }
                3 => { br.read_raw_char(); }
                4 => { br.read_bit_short(); }
                5 => { br.read_bit_short(); }
                6 => { br.read_bit_long(); }
                200..=210 => { br.read_bit_double(); }
                _ => {}
            }
        }
        let pos = br.position_in_bits();
        // 从字段容器后读 raw double（位置点）
        let mut raw = Vec::new();
        for k in 0..6 {
            let p = br.position_in_bits();
            let v = br.read_raw_double();
            raw.push(format!("@{}={:.1}", p, v));
        }
        println!("{} {:X} fixed0={:.0} tailY={:.1} 字段容器后@{}, raw double: {}", e.dxf_class, e.handle, x0, y0, pos, raw.join(" "));
        break;
    }
}
