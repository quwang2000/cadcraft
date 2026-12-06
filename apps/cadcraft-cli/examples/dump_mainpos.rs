use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, dump_main_stream};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !f.guid.contains("89F08ED8") { continue; }
        let has_big = f.tail_fields.iter().any(|s| s.parse::<f64>().map(|v| v.abs()>1e14).unwrap_or(false));
        if !has_big { continue; }
        println!("=== TCH_TEXT {:X} X={} tail大数Y÷2^39={:?} ===", e.handle,
            f.fixed_fields.get(0).unwrap_or(&"".into()),
            f.tail_fields.iter().filter_map(|s| s.parse::<f64>().ok()).filter(|v| v.abs()>1e14).map(|v| v/549755813888.0).collect::<Vec<_>>());
        dump_main_stream(&e.raw_data);
        break;
    }
}
