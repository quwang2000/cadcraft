//! dump 指定天正类的字段详情（named_fields + fixed_fields + tail_fields）。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_class -- <图纸.dwg> [类名...]
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    } else {
        s.to_string()
    }
}

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let classes: Vec<String> = args.collect();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    for e in &ta {
        if !classes.is_empty() && !classes.iter().any(|c| e.dxf_class.eq_ignore_ascii_case(c)) {
            continue;
        }
        println!("=== {} handle={:X} ===", e.dxf_class, e.handle);
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  guid: {}", short(&f.guid, 40));
            println!("  fixed({}): {:?}", f.fixed_fields.len(), f.fixed_fields.iter().map(|s| short(s, 24)).collect::<Vec<_>>());
            println!("  named({}):", f.named_fields.len());
            for (n, v) in &f.named_fields {
                println!("    {} = {}", short(n, 64), short(v, 32));
            }
            println!("  assoc_guid: {}", short(&f.assoc_guid, 40));
            println!("  tail({}): {:?}", f.tail_fields.len(), f.tail_fields.iter().map(|s| short(s, 24)).collect::<Vec<_>>());
        } else {
            println!("  （parse 失败）");
        }
    }
}
