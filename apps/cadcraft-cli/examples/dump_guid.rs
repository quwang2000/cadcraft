//! 遍历天正实体，统计产品 GUID / assoc GUID，找 {209943AA-...} 对应的实体。
use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
use std::collections::BTreeMap;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut guid_class: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in &ta {
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            if !f.guid.is_empty() {
                guid_class.entry(f.guid.clone()).or_default().push(e.dxf_class.clone());
            }
            // 找 assoc_guid = 209943AA
            if f.assoc_guid.contains("209943AA") {
                println!("assoc={}  class={}  handle={:X}", f.assoc_guid, e.dxf_class, e.handle);
            }
        }
    }
    println!("\n=== 产品 GUID -> 类（共 {} 个 GUID）===", guid_class.len());
    for (g, classes) in &guid_class {
        let mut cc = classes.clone(); cc.sort(); cc.dedup();
        println!("  {g} -> {cc:?} ({}个)", classes.len());
    }
}
