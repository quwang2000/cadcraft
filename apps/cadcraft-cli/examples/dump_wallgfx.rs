use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, graphic_records};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let recs = graphic_records(&e.graphic_data);
        let mut types: Vec<u32> = recs.iter().map(|(t,_)| *t).collect();
        types.sort(); types.dedup();
        println!("墙 {:X}: raw={}B graphic={}B  proxy类型={:?}", e.handle, e.raw_data.len(), e.graphic_data.len(), types);
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        // 墙字段流里的大数（÷2^36 坐标）
        let big: Vec<String> = f.fixed_fields.iter().chain(&f.tail_fields).filter(|s| s.parse::<f64>().map(|v| v.abs()>1e14).unwrap_or(false)).cloned().collect();
        println!("   固定字段={:?} 尾字段数={} 大数字段={:?}", f.fixed_fields.len(), f.tail_fields.len(), big.iter().take(6).collect::<Vec<_>>());
    }
}
