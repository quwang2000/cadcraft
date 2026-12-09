use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let typ: u32 = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(14);
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        if !cls.is_empty() && e.dxf_class.to_ascii_uppercase() != cls.to_ascii_uppercase() { continue; }
        let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) else { continue; };
        for r in &g.records {
            let acadrust::entities::ProxyGraphicRecord::Unknown { record_type, data } = r else { continue };
            if *record_type != typ || shown >= 3 { continue; }
            println!("\n[{}] {:X} type{} len={}", e.dxf_class, e.handle, typ, data.len());
            for (i,chunk) in data.chunks(16).enumerate() {
                let hex: Vec<String> = chunk.iter().map(|b| format!("{:02x}", b)).collect();
                let ascii: String = chunk.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
                println!("  {:04x}  {:48}  {}", i*16, hex.join(" "), ascii);
            }
            shown += 1;
        }
    }
}
