use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_else(|| "TCH_MTEXT".into());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == cls).take(1) {
        let raw = &e.raw_data;
        println!("=== {} {:X} raw={}B handle_bits={} ===", e.dxf_class, e.handle, raw.len(), e.handle_bits);
        if let Some(text) = extract_text_stream(raw, e.handle_bits) {
            println!("text 流 {} 字节:", text.len());
            // 搜 \U+019A / \U+01B2 / \U+0199 等 escape 序列 (ASCII)
            for esc in ["\\U+019A", "\\U+01B2", "\\U+0199", "\\U+0193", "\\U+01AB", "\\U+01C5", "\\U+01DB"] {
                let pat = esc.as_bytes();
                let mut pos = Vec::new();
                for i in 0..text.len().saturating_sub(pat.len()) {
                    if &text[i..i+pat.len()] == pat { pos.push(i); }
                }
                println!("  {} 命中 {} 次: {:?}", esc, pos.len(), pos.iter().take(6).map(|p| format!("{}", p)).collect::<Vec<_>>().join(","));
            }
            // 搜所有 \U+ 出现位置
            let mut ue = Vec::new();
            for i in 0..text.len().saturating_sub(6) {
                if text[i] == b'\\' && (text[i+1] == b'U' || text[i+1] == b'u') && text[i+2] == b'+' {
                    let hex = String::from_utf8_lossy(&text[i+3..i+7]).to_string();
                    ue.push((i, hex));
                }
            }
            println!("  \\U+ 总数 {} 个，前 30 个:", ue.len());
            for (i, h) in ue.iter().take(30) {
                println!("    @{} \\U+{}", i, h);
            }
            // dump text 流开头 512 字节 hex
            println!("  text hex 前 256 字节:");
            for r in (0..256.min(text.len())).step_by(16) {
                let end = (r+16).min(text.len());
                let h: Vec<String> = text[r..end].iter().map(|b| format!("{:02x}", b)).collect();
                let a: String = text[r..end].iter().map(|&b| if b >= 0x20 && b < 0x7f { b as char } else { '.' }).collect();
                println!("    {:04x}: {}  {}", r, h.join(" "), a);
            }
        } else {
            println!("  (无 text 流)");
        }
    }
}
