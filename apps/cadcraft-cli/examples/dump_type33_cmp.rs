use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 对每个 cls 实体，收集 type33 的 0x08241048 子类型 payload，对比前 3 个
    for e in &ta {
        if !cls.is_empty() && e.dxf_class.to_ascii_uppercase() != cls.to_ascii_uppercase() { continue; }
        let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) else { continue; };
        let mut samples: Vec<Vec<u8>> = Vec::new();
        for r in &g.records {
            if let acadrust::entities::ProxyGraphicRecord::Unknown { record_type: 33, data } = r {
                if data.len() >= 8 && u32::from_le_bytes(data[4..8].try_into().unwrap()) == 0x08241048 {
                    samples.push(data.clone());
                }
            }
        }
        if samples.len() >= 2 {
            println!("[{}] {:X} 有 {} 个 0x08241048 箭头，对比前 2 个：", e.dxf_class, e.handle, samples.len());
            for (i, s) in samples.iter().take(2).enumerate() {
                let hex: Vec<String> = s.iter().map(|b| format!("{:02x}", b)).collect();
                println!("  [{}] len={} {}", i, s.len(), hex.join(" "));
            }
            // 逐字节对比
            let a = &samples[0]; let b = &samples[1];
            print!("  差异字节 offset: ");
            for i in 0..a.len().min(b.len()) {
                if a[i] != b[i] { print!("{} ", i); }
            }
            println!();
            return; // 只看一个实体
        }
    }
}
