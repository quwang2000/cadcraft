use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

fn bit_at(raw: &[u8], pos: usize) -> u8 {
    if pos / 8 >= raw.len() { return 0; }
    (raw[pos / 8] >> (pos % 8)) & 1
}

fn read16_le(raw: &[u8], pos: usize) -> u16 {
    let mut v = 0u16;
    for i in 0..16 { v |= (bit_at(raw, pos + i) as u16) << i; }
    v
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_else(|| "TCH_MTEXT".into());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == cls).take(1) {
        let raw = &e.raw_data;
        println!("=== {} {:X} raw={}B ===", e.dxf_class, e.handle, raw.len());
        let total = raw.len() * 8;
        // 扫描所有 bit 位置，读 16-bit LSB，找 0x19a/0x1b2/0x199/0x1a4 等密文
        let targets = [0x19a, 0x1b2, 0x199, 0x19b, 0x1a4, 0x1a6, 0x1a2, 0x1cc, 0xd1, 0xe6];
        for t in targets {
            let mut hits = Vec::new();
            for pos in 0..total.saturating_sub(16) {
                if read16_le(raw, pos) == t { hits.push(pos); }
            }
            println!("  {:04x} (LSB 16bit) 命中 {} 次: {:?}", t, hits.len(),
                hits.iter().take(8).map(|p| format!("{}", p)).collect::<Vec<_>>().join(","));
        }
        // 也搜 0x19a 的连续 run（0x19a 0x1b2 0x19a 0x1b2 重复）
        let mut runs = Vec::new();
        let mut i = 0;
        while i < total.saturating_sub(16) {
            let u = read16_le(raw, i);
            if u == 0x19a || u == 0x1b2 || u == 0x199 || u == 0x19b {
                let start = i;
                let mut units = Vec::new();
                while i < total.saturating_sub(16) && units.len() < 30 {
                    let v = read16_le(raw, i);
                    if v == 0x19a || v == 0x1b2 || v == 0x199 || v == 0x19b {
                        units.push(v); i += 16;
                    } else { break; }
                }
                if units.len() >= 6 { runs.push((start, units)); }
            } else { i += 1; }
        }
        println!("  密文 run (bit 位置):");
        for (start, units) in runs.iter().take(10) {
            println!("    bit={} units={:x?}", start,
                units.iter().map(|u| format!("{:x}", u)).collect::<Vec<_>>());
        }
    }
}
