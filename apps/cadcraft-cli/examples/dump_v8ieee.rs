use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        println!("=== WALL {:X} raw={}B ===", e.handle, e.raw_data.len());
        // 目标坐标的 IEEE double 字节（小端）
        let targets: [(f64, &str); 5] = [
            (-2081.50, "Y1"),
            (253064.00, "X1"),
            (2070.00, "height"),
            (250.00, "thick"),
            (-1404.55, "Y2"),
        ];
        for (v, name) in targets {
            let bytes = v.to_le_bytes();
            println!("  {}={} bytes: {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}", name, v, bytes[0],bytes[1],bytes[2],bytes[3],bytes[4],bytes[5],bytes[6],bytes[7]);
            // 在 raw_data 里按字节对齐搜索（也搜 bit 偏移 0-7 的移位版）
            for bitoff in 0..8 {
                // 构造移位后的目标字节串（近似：直接用原始字节在非字节对齐位置找前 4 字节）
                let mut found = Vec::new();
                for i in 0..e.raw_data.len().saturating_sub(8) {
                    // 检查字节 i..i+8 是否接近目标（允许 bit 移位造成的 ±1 字节误差：比较前 6 字节）
                    if e.raw_data[i] == bytes[0] && e.raw_data[i+1] == bytes[1] && e.raw_data[i+2] == bytes[2] {
                        found.push(i);
                    }
                }
                if !found.is_empty() {
                    println!("    {} 前3字节匹配 @byte {}", name, found.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
                }
            }
        }
        n += 1;
    }
}
