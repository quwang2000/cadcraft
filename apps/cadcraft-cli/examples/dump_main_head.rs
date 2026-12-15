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
        let text_start = extract_text_stream(raw, e.handle_bits).map(|_| ()).is_some();
        // dump raw_data 前 256 字节（main 流开头）
        println!("--- raw_data 前 256 字节（main 流）---");
        for r in (0..256.min(raw.len())).step_by(16) {
            let end = (r+16).min(raw.len());
            let h: Vec<String> = raw[r..end].iter().map(|b| format!("{:02x}", b)).collect();
            let a: String = raw[r..end].iter().map(|&b| if b>=0x20 && b<0x7f { b as char } else { '.' }).collect();
            println!("  {:04x}: {}  {}", r, h.join(" "), a);
        }
        // 搜单字节 0x9a / 0xb2（CIF 单字节编码的密文候选）
        for (name, b) in [("0x9a", 0x9au8), ("0xb2", 0xb2u8), ("0x99", 0x99u8), ("0x93", 0x93u8), ("0x1a", 0x1au8)] {
            let pos: Vec<usize> = raw.iter().enumerate().filter(|(_, x)| **x==b).map(|(i,_)| i).collect();
            println!("  单字节 {:02x} 命中 {} 次: {:?}", b, pos.len(), pos.iter().take(10).map(|p| format!("{:x}",p)).collect::<Vec<_>>().join(","));
        }
    }
}
