use std::collections::BTreeMap;
use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // class -> fixed[1] distinct value -> count
    let mut m: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for e in &ta {
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        let entry = m.entry(e.dxf_class.clone()).or_default();
        let k = f.fixed_fields.get(1).cloned().unwrap_or_else(|| "<none>".into());
        *entry.entry(k).or_default() += 1;
    }
    for (cls, vals) in &m {
        let summary = vals.iter().map(|(k,v)| format!("{}x{}", k, v)).collect::<Vec<_>>().join(", ");
        println!("{:22} -> {}", cls, summary);
    }
}
