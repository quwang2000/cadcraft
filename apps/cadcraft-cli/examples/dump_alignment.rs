//! dump 所有天正文字的 alignment（tail[3]）+ 内容，归纳枚举语义。
//! 用法：cargo run -p cadcraft-cli --example dump_alignment -- <图纸.dwg>
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // alignment 值 -> (次数, 示例内容)
    let mut by_align: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    for e in &ta {
        let up = e.dxf_class.to_ascii_uppercase();
        if !up.contains("TEXT") && !up.contains("MTEXT") && !up.contains("DIMENSION") {
            continue;
        }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue };
        let content = f.named_fields.iter().find(|(n, _)| !n.is_empty()).map(|(n, _)| n.clone()).unwrap_or_default();
        let height = f.tail_fields.get(1).cloned().unwrap_or_default();
        let rot = f.tail_fields.get(2).cloned().unwrap_or_default();
        let align = f.tail_fields.get(3).cloned().unwrap_or_default();
        let entry = by_align.entry(align.clone()).or_insert((0, Vec::new()));
        entry.0 += 1;
        if entry.1.len() < 6 {
            let c: String = content.chars().take(14).collect();
            entry.1.push(format!("[{}] h={height} rot={rot} {c:?}", e.dxf_class));
        }
    }
    println!("=== 对齐值分布（{} 个不同值）===", by_align.len());
    for (align, (cnt, examples)) in &by_align {
        println!("\n  alignment={align}  ({cnt} 个)");
        for ex in examples {
            println!("      {ex}");
        }
    }
}
