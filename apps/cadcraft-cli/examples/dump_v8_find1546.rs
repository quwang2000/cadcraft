//! 在 text 流原始字节里搜 46 15(0x1546 LE) 与 00 11(0x1100 LE)，并打印上下文。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        if n >= 1 { break; }
        let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        println!("=== {} {:X} text={}B ===", e.dxf_class, e.handle, t.len());
        for pat in [[0x46u8,0x15],[0x00,0x11]] {
            println!("  搜索 {:02x}{:02x}:", pat[0], pat[1]);
            for i in 0..t.len().saturating_sub(1) {
                if t[i]==pat[0] && t[i+1]==pat[1] {
                    let lo = i.saturating_sub(4); let hi=(i+6).min(t.len());
                    let ctx: String = t[lo..hi].iter().map(|x| format!("{:02x}",x)).collect::<Vec<_>>().join(" ");
                    println!("    byte {} (bit{}): ... {} ...", i, i*8, ctx);
                }
            }
        }
        n+=1;
    }
}
