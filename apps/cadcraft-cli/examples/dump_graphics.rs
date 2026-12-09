use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !cls.is_empty() && e.dxf_class.to_ascii_uppercase() != cls.to_ascii_uppercase() { continue; }
        let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) else { continue; };
        let mut shown = 0;
        for r in &g.records {
            let acadrust::entities::ProxyGraphicRecord::Unknown { record_type, data } = r else { continue };
            if *record_type != 29 || shown >= 2 { continue; }
            println!("\n[{}] {:X} type29 len={}", e.dxf_class, e.handle, data.len());
            for (i,chunk) in data.chunks(16).enumerate() {
                let hex: Vec<String> = chunk.iter().map(|b| format!("{:02x}", b)).collect();
                let ascii: String = chunk.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
                println!("  {:04x}  {:48}  {}", i*16, hex.join(" "), ascii);
            }
            shown += 1;
        }
    }
}
