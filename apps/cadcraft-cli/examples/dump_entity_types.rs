use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
use std::collections::BTreeMap;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 按 dxf_class 聚合：数量 + graphic_data 图元类型分布 + raw_data 大小
    let mut by_class: BTreeMap<String, (usize, BTreeMap<u32, usize>, usize, usize)> = BTreeMap::new();
    for e in &ta {
        let entry = by_class.entry(e.dxf_class.clone()).or_insert((0, BTreeMap::new(), 0, 0));
        entry.0 += 1;
        entry.2 += e.graphic_data.len();
        entry.3 += e.raw_data.len();
        if let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) {
            for r in &g.records {
                if let acadrust::entities::ProxyGraphicRecord::Unknown { record_type, .. } = r {
                    *entry.1.entry(*record_type).or_default() += 1;
                }
            }
        }
    }
    println!("天正实体 {} 个，类型 {} 类\n", ta.len(), by_class.len());
    for (cls, (n, types, gd, raw)) in &by_class {
        let ts: Vec<String> = types.iter().map(|(t, c)| format!("{}({})", t, c)).collect();
        println!("{:28} n={:4} graphic={:6}B raw={:6}B  图元: {}", cls, n, gd, raw, ts.join(" "));
    }
}
