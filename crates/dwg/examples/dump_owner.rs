//! dump 天正实体的 owner（所属空间/块），判断坐标是绝对还是相对块。
//! 用法：cargo run -p cadcraft-dwg --example dump_owner -- <图纸.dwg>
use std::env;
use std::fs;
use std::io::Cursor;

fn main() {
    let path = env::args().nth(1).expect("dwg 路径");
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(
        Cursor::new(&bytes),
        acadrust::DwgReadOptions::failsafe(),
    )
    .read_with_stats()
    .map_err(|e| format!("DWG: {e}"))
    .unwrap();
    let doc = &outcome.document;

    // 块名 -> handle 映射
    let mut block_names = std::collections::HashMap::new();
    for br in doc.block_records.iter() {
        block_names.insert(br.handle, br.name.clone());
    }
    println!("块记录 {} 个", block_names.len());

    // 天正实体 owner 分布
    let mut owner_count: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut examples: Vec<(String, String, String)> = Vec::new();
    for e in doc.entities() {
        let (cls, owner) = match e {
            acadrust::entities::EntityType::Unknown(u) => (u.dxf_name.clone(), u.common.owner_handle),
            acadrust::entities::EntityType::Extended(x) => {
                if let acadrust::entities::ExtendedEntityData::Proxy(p) = &x.data {
                    (p.dxf_subclass.clone(), x.common.owner_handle)
                } else {
                    continue;
                }
            }
            _ => continue,
        };
        let up = cls.to_ascii_uppercase();
        if !up.starts_with("TCH") && !up.starts_with("CN:") {
            continue;
        }
        let owner_name = block_names.get(&owner).cloned().unwrap_or_else(|| format!("{owner:?}"));
        *owner_count.entry(owner_name.clone()).or_insert(0usize) += 1;
        if examples.len() < 25 {
            examples.push((cls, owner_name, format!("{owner:?}")));
        }
    }
    println!("\n=== 天正实体 owner 分布 ===");
    for (name, c) in &owner_count {
        println!("  {name}: {c}");
    }
    println!("\n=== 示例（前 25）===");
    for (cls, name, h) in &examples {
        println!("  {cls} owner={name} ({h})");
    }
}
