//! dump 各天正实体 fixed_fields（前几项），找「图元比例」。
use std::collections::BTreeMap;
use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // class -> (fixed[0], fixed[1], fixed[2]) 值出现计数
    let mut m: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for e in &ta {
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !matches!(e.dxf_class.as_str(), "TCH_ELEVATION"|"TCH_DIMENSION2"|"TCH_DIMENSION"|"TCH_DRAWINGINDEX"|"TCH_INDEXPOINTER"|"TCH_COMPOSING"|"TCH_RADIUSDIM") { continue; }
        let entry = m.entry(e.dxf_class.clone()).or_default();
        let key = format!("{:?} | {:?} | {:?}", f.fixed_fields.get(0), f.fixed_fields.get(1), f.fixed_fields.get(2));
        *entry.entry(key).or_default() += 1;
    }
    for (cls, vals) in &m {
        println!("=== {} ===", cls);
        for (k, v) in vals { println!("  fixed[0..2]= {}  ({} 个)", k, v); }
    }
}
