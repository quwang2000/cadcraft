use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_field_v9, extract_position_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut rot_buckets: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for e in &ta {
        if e.dxf_class != "TCH_OPENING" { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let t = extract_text_stream(&e.raw_data, e.handle_bits).unwrap();
        let strings = parse_text_strings(&t);
        let mut assoc = false; let mut tail: Vec<String> = Vec::new();
        for s in &strings {
            if s.starts_with('{') && s.ends_with('}') && !s.contains("89F08ED8") { assoc = true; continue; }
            let u: Vec<u16> = s.encode_utf16().collect();
            if assoc && u.iter().all(|&x| (0xD0..=0xE9).contains(&x) || (0x152..=0x1B2).contains(&x)) {
                tail.push(String::from_utf8_lossy(&decrypt_field_v9(&u)).into_owned());
            }
        }
        let rot = tail.get(4).and_then(|s| s.parse::<f64>().ok()).unwrap_or(-999.0);
        let key = format!("{:.2}", rot);
        *rot_buckets.entry(key).or_insert(0) += 1;
    }
    println!("门窗旋转角分布:");
    for (k, v) in &rot_buckets { println!("  旋转 {k}: {v} 个"); }
}
