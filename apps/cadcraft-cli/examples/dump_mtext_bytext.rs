use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let kw = env::args().nth(2).unwrap_or_else(|| "设计依据".to_string());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_MTEXT" { continue; }
        let f = match parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) { Some(f) => f, None => continue };
        // 内容 = named_fields 最后一个明文
        let content = f.named_fields.iter().rev().find(|(n,_)| !n.is_empty() && !n.starts_with("T20")).map(|(n,_)| n.clone()).unwrap_or_default();
        if !content.contains(&kw) { continue; }
        println!("=== TCH_MTEXT {:X} 内容={:?} ===", e.handle, content.chars().take(20).collect::<String>());
        println!("  tail_fields: {:?}", f.tail_fields);
        n += 1;
        if n >= 3 { break; }
    }
}
