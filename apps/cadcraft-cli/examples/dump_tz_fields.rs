//! dump 天正实体的命名字段（named_fields），找「制图比例」字段。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_fields -- <图纸.dwg>
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 字段名 -> (出现次数, 示例值 -> 次数)
    let mut names: BTreeMap<String, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
    let mut total = 0usize;
    for e in &ta {
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        for (n, v) in &f.named_fields {
            let entry = names.entry(n.clone()).or_default();
            entry.0 += 1;
            *entry.1.entry(v.clone()).or_default() += 1;
            total += 1;
        }
    }

    println!("=== 天正实体 {} 个，named_fields 总数 {}，去重字段名 {} ===", ta.len(), total, names.len());
    println!("\n=== 含「比例/scale」的字段 ===");
    let mut hit = 0;
    for (n, (cnt, vals)) in &names {
        let low = n.to_ascii_lowercase();
        if n.contains("比例") || low.contains("scale") {
            hit += 1;
            println!("  {n} ({cnt} 次): {:?}", vals.keys().take(10).collect::<Vec<_>>());
        }
    }
    if hit == 0 {
        println!("  （无）");
    }
    println!("\n=== 全部字段名（{}) ===", names.len());
    for (n, (cnt, _)) in &names {
        println!("  {n}: {cnt}");
    }
}
