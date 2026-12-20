//! 全实体 text 流搜 46 15 / 15 46 / 00 11，报告哪个实体、哪个字节、上下文。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let pats: [(&str,[u8;2]);3] = [("4615(0x1546LE)",[0x46,0x15]), ("1546(0x1546BE)",[0x15,0x46]), ("0011(0x1100LE)",[0x00,0x11])];
    for e in &ta {
        let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue; };
        for (name,pat) in &pats {
            for i in 0..t.len().saturating_sub(1) {
                if t[i]==pat[0] && t[i+1]==pat[1] {
                    let lo = i.saturating_sub(2); let hi=(i+4).min(t.len());
                    let ctx: String = t[lo..hi].iter().map(|x| format!("{:02x}",x)).collect::<Vec<_>>().join(" ");
                    println!("{} {:X} {} @byte{}: {} {}", e.dxf_class, e.handle, name, i, ctx, if i%2==0 {"[偶数对齐]" } else {"[奇数对齐]"});
                }
            }
        }
    }
    println!("（搜索完成）");
}
