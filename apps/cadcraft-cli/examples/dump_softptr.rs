//! dump 天正实体的 fixed_fields/tail_fields + 软指针 handle，用于定位「区域」关联对象。
use std::env; use std::fs; use std::path::PathBuf;
use std::collections::BTreeMap;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 天正实体 handle -> class 映射
    let mut hmap: BTreeMap<u64, String> = BTreeMap::new();
    for e in &ta { hmap.insert(e.handle, e.dxf_class.clone()); }

    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        if shown >= 6 { break; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        println!("=== {} handle={:X} guid={} ===", e.dxf_class, e.handle, &f.guid[..f.guid.len().min(20)]);
        println!("  assoc={}", &f.assoc_guid[..f.assoc_guid.len().min(40)]);
        for (i, s) in f.fixed_fields.iter().enumerate() {
            let hint = if let Ok(v) = s.parse::<u64>() { format!("  [整数 {}]", v) } else { String::new() };
            println!("  fixed[{}] = {}{}", i, s, hint);
        }
        for (i, s) in f.tail_fields.iter().enumerate() {
            println!("  tail[{}] = {}", i, s);
        }
        println!("  named = {:?}", f.named_fields.iter().take(4).collect::<Vec<_>>());
        shown += 1;
    }
    // 检查软指针 handle 是否指向另一个天正实体
    println!("\n=== 软指针 handle 解析 ===");
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        for s in &f.fixed_fields {
            if let Ok(h) = u64::from_str_radix(s.trim(), 10) {
                if (0x100..0x100000).contains(&h) {
                    if let Some(c) = hmap.get(&h) {
                        println!("  {}({}) 软指针 {:X} -> 天正实体 {}", e.dxf_class, e.handle, h, c);
                    }
                }
            }
        }
    }
}
