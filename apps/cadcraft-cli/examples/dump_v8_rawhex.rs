use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let nbytes: usize = env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(64);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        println!("=== {} {:X}: raw {} bytes, handle_bits {} ===", class, e.handle, e.raw_data.len(), e.handle_bits);
        let end = nbytes.min(e.raw_data.len());
        for (i, chunk) in e.raw_data[..end].chunks(16).enumerate() {
            let off = i * 16;
            let hexs: Vec<String> = chunk.iter().map(|b| format!("{:02X}", b)).collect();
            let ascii: String = chunk.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
            println!("  {:04X}: {:<47} {}", off, hexs.join(" "), ascii);
        }
    }
}
