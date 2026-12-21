use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

// 按 handle dump 指定柱子的 raw_data hex（前 N 字节），对比 OK vs 丢的柱子结构。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let target = env::args().nth(2).unwrap_or_else(|| "5EC".to_string());
    let nbytes: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(100);
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" { continue; }
        if format!("{:X}", e.handle) != target { continue; }
        println!("=== COLUMN {} raw {}B handle_bits {} ===", target, e.raw_data.len(), e.handle_bits);
        let end = nbytes.min(e.raw_data.len());
        for (i, chunk) in e.raw_data[..end].chunks(16).enumerate() {
            let off = i * 16;
            let hexs: Vec<String> = chunk.iter().map(|b| format!("{:02X}", b)).collect();
            let ascii: String = chunk.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
            println!("  {:04X}: {:<47} {}", off, hexs.join(" "), ascii);
        }
    }
}
