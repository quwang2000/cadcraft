//! 对比多个 TCH_WALL 的 raw_data，找「变化」的字节（坐标/高度等几何字段）。
//! 结构相同的字段（固定字段/字段容器）不变，几何（起终点/高度）随墙而异。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let walls: Vec<_> = ta.iter().filter(|e| e.dxf_class == "TCH_WALL").collect();
    if walls.len() < 2 { println!("墙太少"); return; }
    let n = walls.len().min(6);
    // 取每个墙的 main 流（前 min_len 字节）
    let min_len = walls.iter().take(n).map(|e| e.raw_data.len()).min().unwrap();
    // 每字节位置，统计这 n 个墙在该字节是否一致
    for byte_off in 0..min_len {
        let base = walls[0].raw_data[byte_off];
        let all_same = walls[..n].iter().all(|e| e.raw_data[byte_off] == base);
        if !all_same {
            let vals: Vec<String> = walls[..n].iter()
                .map(|e| format!("{:02x}", e.raw_data[byte_off])).collect();
            println!("byte {} (bit {}..{}): {}   [{}]", byte_off, byte_off*8, byte_off*8+8, vals.join(" "), walls.iter().take(n).map(|e| format!("{:X}", e.handle)).collect::<Vec<_>>().join(","));
        }
    }
    // 也打印第一个墙的 full hex（前 64B）作参照
    println!("--- 第1个墙 raw 前64B ---");
    let hex: String = walls[0].raw_data[..64].iter().map(|x| format!("{:02x}", x)).collect();
    println!("{}", hex);
}
