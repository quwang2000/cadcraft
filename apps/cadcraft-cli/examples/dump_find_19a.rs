use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_else(|| "TCH_MTEXT".into());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == cls).take(2) {
        let raw = &e.raw_data;
        println!("=== {} {:X} raw={}B ===", e.dxf_class, e.handle, raw.len());
        // 搜 0x19a(9a 01) 0x1b2(b2 01) 0x199(99 01) 0x19b(9b 01) 的 UTF-16LE 字节（不限对齐）
        for (name, pat) in [("19a", [0x9a,0x01].as_slice()), ("1b2", [0xb2,0x01].as_slice()),
                            ("199", [0x99,0x01].as_slice()), ("19b", [0x9b,0x01].as_slice()),
                            ("d0-e9区", [0xe6,0x01].as_slice()), ("d1e6", [0xd1,0xe6].as_slice())] {
            let mut pos = Vec::new();
            for i in 0..raw.len().saturating_sub(1) {
                if raw[i] == pat[0] && raw[i+1] == pat[1] { pos.push(i); }
            }
            println!("  {:6} ({} {:02x}) 出现 {} 次: {:?}", name, pat[0], pat[1], pos.len(),
                pos.iter().take(12).map(|p| format!("{:x}", p)).collect::<Vec<_>>().join(","));
        }
        // dump 0x1e0~0x220 区域 hex（@byte494 附近 = 0x1ee）
        let base = 0x1d0;
        println!("  hex @0x{:x}:", base);
        for r in (base..(base+0x60).min(raw.len())).step_by(16) {
            let end = (r+16).min(raw.len());
            let hex: Vec<String> = raw[r..end].iter().map(|b| format!("{:02x}", b)).collect();
            println!("    {:04x}: {}", r, hex.join(" "));
        }
    }
}
