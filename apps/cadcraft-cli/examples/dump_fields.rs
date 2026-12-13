//! dump 天正字段表：对 TDbSheet / TDbDimension / TDbAxisLabelSet 各 dump 出
//! fixed/named/tail 完整列表（含解密值），用于确定字段分布后实现字段表方法。
//! 用法：cargo run -p cadcraft-cli --example dump_fields -- "<图纸.dwg>"
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng, TianzhengReader};

/// 目标实体类名（含 cn:TDb* 报存形态）。
fn is_target(dxf_class: &str) -> Option<&'static str> {
    let c = dxf_class.to_ascii_uppercase();
    if c.contains("SHEET") {
        Some("TDbSheet")
    } else if c.contains("DIMENSION") {
        Some("TDbDimension")
    } else if c.contains("AXIS") && c.contains("LABEL") {
        Some("TDbAxisLabelSet")
    } else if c.contains("MULTILEADER") {
        Some("TDbSymbMultiLeader")
    } else if c.contains("COMPOSING") {
        Some("TDbSymbComposing")
    } else if c.contains("ARROW") {
        Some("TDbSymbArrow")
    } else if c.contains("WALL") {
        Some("TDbWall")
    } else {
        None
    }
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 先统计目标实体的类名分布
    let mut classes = std::collections::BTreeMap::new();
    for e in &ta {
        if is_target(&e.dxf_class).is_some() {
            *classes.entry(e.dxf_class.clone()).or_insert(0usize) += 1;
        }
    }
    println!("=== 目标实体类名分布 ===");
    for (c, n) in &classes {
        println!("  {c}: {n}");
    }

    for e in &ta {
        let Some(kind) = is_target(&e.dxf_class) else { continue };
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue };
        let ver = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
            .map(|r| (r.version, r.field_version));

        println!("\n======================================================");
        println!("{} 类={} handle={:X} 版本={:?} raw={}B", kind, e.dxf_class, e.handle, ver, e.raw_data.len());
        println!("guid        = {}", f.guid);
        println!("assoc_guid  = {}", f.assoc_guid);
        println!("fixed({}) = {:?}", f.fixed_fields.len(), f.fixed_fields);
        println!("named({}):", f.named_fields.len());
        for (i, (n, v)) in f.named_fields.iter().enumerate() {
            let nn: String = n.chars().take(40).collect();
            let vv: String = v.chars().take(40).collect();
            println!("    named[{i}] = ({nn:?}, {vv:?})");
        }
        println!("tail({}) = {:?}", f.tail_fields.len(), f.tail_fields);
    }
}
