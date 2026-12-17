use std::collections::BTreeMap;
use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !matches!(e.dxf_class.as_str(), "TCH_DRAWINGINDEX" | "TCH_INDEXPOINTER") { continue; }
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits);
        println!("=== {} handle={:X} ===", e.dxf_class, e.handle);
        if let Some(f) = &f {
            println!("  fixed[0..3] = {:?}", f.fixed_fields.iter().take(4).collect::<Vec<_>>());
            println!("  tail = {:?}", f.tail_fields.iter().take(16).collect::<Vec<_>>());
            // named fields, esp T20xx
            let t20: Vec<_> = f.named_fields.iter().filter(|(n,_)| n.starts_with("T20") || n.starts_with("TDBX")).collect();
            let txt: Vec<_> = f.named_fields.iter().filter(|(n,v)| !n.is_empty() && !n.starts_with("T20") && !n.starts_with("TDBX") && !v.is_empty()).map(|(n,v)| (n.as_str(), v.as_str())).collect();
            println!("  T20xx named = {:?}", t20);
            println!("  text named = {:?}", txt);
        } else {
            println!("  (no v9 fields)");
        }
    }
}
