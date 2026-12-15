use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_MTEXT").take(2) {
        let raw = &e.raw_data;
        println!("=== {:X} raw len={} ===", e.handle, raw.len());
        // 搜密文 code unit 的 UTF-16 LE 字节：0x19a=9a 01, 0x19b=9b 01, 0x1b2=b2 01
        let mut hits = Vec::new();
        for i in 0..raw.len().saturating_sub(1) {
            let u = u16::from_le_bytes([raw[i], raw[i+1]]);
            if (0x190..=0x1E0).contains(&u) && i % 2 == 0 {
                hits.push((i, u));
            }
        }
        // 合并连续的命中
        let mut runs: Vec<(usize, usize, Vec<u16>)> = Vec::new();
        for (i, u) in hits {
            match runs.last_mut() {
                Some((_, end, v)) if *end == i => { *end = i + 2; v.push(u); }
                _ => runs.push((i, i + 2, vec![u])),
            }
        }
        for (start, end, v) in runs.iter().filter(|r| r.2.len() >= 3) {
            println!("  @byte {} len={} units={:04x?}", start, v.len(),
                v.iter().map(|u| format!("{:x}", u)).collect::<Vec<_>>().join(" "));
            let _ = end;
        }
    }
}
