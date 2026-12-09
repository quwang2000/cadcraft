use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
use std::collections::BTreeMap;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 统计各 type 的 payload 长度分布
    let mut lens: BTreeMap<u32, BTreeMap<usize, usize>> = BTreeMap::new();
    for e in &ta {
        let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) else { continue; };
        for r in &g.records {
            if let acadrust::entities::ProxyGraphicRecord::Unknown { record_type, data } = r {
                *lens.entry(*record_type).or_default().entry(data.len()).or_default() += 1;
            }
        }
    }
    for (t, ls) in &lens {
        let s: Vec<String> = ls.iter().map(|(l, c)| format!("{}B×{}", l, c)).collect();
        println!("type {:2}: {}", t, s.join(" "));
    }
}
