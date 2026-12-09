use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
use std::collections::BTreeMap;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // type 33 的 u32[1]（子类型）分布 + 示例
    let mut subtypes: BTreeMap<u32, usize> = BTreeMap::new();
    let mut examples: BTreeMap<u32, (String, Vec<u8>)> = BTreeMap::new();
    for e in &ta {
        let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) else { continue; };
        for r in &g.records {
            if let acadrust::entities::ProxyGraphicRecord::Unknown { record_type: 33, data } = r {
                if data.len() < 8 { continue; }
                let st = u32::from_le_bytes(data[4..8].try_into().unwrap());
                *subtypes.entry(st).or_default() += 1;
                examples.entry(st).or_insert_with(|| (e.dxf_class.clone(), data.clone()));
            }
        }
    }
    println!("type 33 子类型（u32[1]）分布：");
    for (st, n) in &subtypes {
        let (cls, data) = &examples[st];
        // dump 前 40 字节 hex
        let hex: Vec<String> = data.iter().take(40).map(|b| format!("{:02x}", b)).collect();
        println!("  0x{:08x} ×{:4}  例[{}] len={} hex={}", st, n, cls, data.len(), hex.join(" "));
    }
}
