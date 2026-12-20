use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        // raw_data 前 120 字节 hex（找 58871 = 0x40ECC2E000000000 或起点 double）
        println!("WALL {:X} raw={}B 前120字节:", e.handle, e.raw_data.len());
        let hex: Vec<String> = e.raw_data.iter().take(120).enumerate()
            .map(|(i, b)| if i % 8 == 0 { format!("\n  [{:3}] ", i) } else { String::new() } + &format!("{:02x} ", b))
            .collect();
        println!("{}", hex.concat());
        // 搜 58871.0 的 IEEE double 字节（0x40ECC2E000000000 或附近）和 28718.5
        let target1 = 58871.0f64.to_le_bytes();
        let target2 = 28718.5f64.to_le_bytes();
        println!("  58871.0 = {:02x?}", target1);
        println!("  28718.5 = {:02x?}", target2);
        // 在 raw_data 里搜这两个 double 的字节位置
        for (name, tgt) in [("58871", target1), ("28718.5", target2)] {
            for i in 0..e.raw_data.len().saturating_sub(8) {
                if e.raw_data[i..i+8] == tgt {
                    println!("  找到 {name} @byte{i}");
                    break;
                }
            }
        }
        break;
    }
}
