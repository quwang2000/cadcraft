use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(4);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits);
        println!("=== {} {:X} ===", class, e.handle);
        if let Some(f) = &f {
            println!("  named_fields: {:?}", f.named_fields.iter().map(|(n,v)| (n.clone(), v.chars().take(20).collect::<String>())).collect::<Vec<_>>());
            println!("  tail_fields({}): {:?}", f.tail_fields.len(), f.tail_fields);
            println!("  fixed_fields: {:?}", f.fixed_fields);
            if !f.guid.is_empty() { println!("  guid={}", f.guid); }
        }
    }
}
