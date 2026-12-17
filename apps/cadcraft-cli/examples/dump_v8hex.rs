//! hex dump 墙 raw_data 前 190 字节（main 流）+ 文本流边界，逐字节看结构。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        println!("=== WALL {:X} raw={}B handle_bits={} ===", e.handle, e.raw_data.len(), e.handle_bits);
        // 前 60 字节 hex
        for (i, byte) in e.raw_data.iter().take(60).enumerate() {
            print!("{:02x} ", byte);
            if i % 16 == 15 { println!(); }
        }
        println!();
        n += 1;
        if n >= 1 { break; }
    }
}
