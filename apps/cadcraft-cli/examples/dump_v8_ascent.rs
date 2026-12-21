use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn bd(raw: &[u8], bit: i64) -> (f64, i64) {
    let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
    r.set_position_in_bits(bit);
    let v = r.read_bit_double();
    (v, r.position_in_bits() - bit)
}

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_ASCENT".to_string());
    let handle: u64 = env::args().nth(3).and_then(|s| u64::from_str_radix(&s,16).ok()).unwrap_or(0);
    for e in &ta {
        if e.dxf_class != class || (handle != 0 && e.handle != handle) { continue; }
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("=== {} {:X} main={}bit ===", class, e.handle, total);
        let coord = |v: f64| v.is_finite() && v.abs() > 100.0 && v.abs() < 1e7;
        // 扫描 raw short = 顶点数 N（3~20），然后读 N 组 (BD×3 顶点 + BD elevation)
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0i64;
        let mut found = 0;
        while i < total - 100 && found < 5 {
            br.set_position_in_bits(i);
            let n = br.read_raw_short();
            if !(3..=20).contains(&n) { i += 1; continue; }
            // 读 N 组：BD(Y) + BD(Z) + BD(X) + BD(elevation)
            let mut p = br.position_in_bits();
            let mut ok = true;
            let mut verts = Vec::new();
            for _ in 0..n {
                let (y,l1) = bd(&e.raw_data, p);
                let (z,l2) = bd(&e.raw_data, p+l1);
                let (x,l3) = bd(&e.raw_data, p+l1+l2);
                let (el,l4) = bd(&e.raw_data, p+l1+l2+l3);
                p += l1+l2+l3+l4;
                if !coord(x) || !coord(y) || z.abs() > 5000.0 || el.abs() > 5000.0 { ok = false; break; }
                verts.push((x, y, z));
            }
            if ok {
                println!("  N={n} @bit{i}: {:?}", verts);
                found += 1;
                i = p;
            } else { i += 1; }
        }
        if handle != 0 { break; }
    }
}
