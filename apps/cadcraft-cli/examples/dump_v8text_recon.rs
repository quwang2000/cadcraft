//! 侦察：dump 大通湖建筑物.dwg (V8 version=2) 文字实体的 text 流，
//! 重点看开头 code unit 0x1546/0x1100 的「第四种编码」。
//! 用法：cargo run -p cadcraft-cli --example dump_v8text_recon -- <dwg>
use std::env;
use std::path::PathBuf;

use craft_dwg::tianzheng::{
    decrypt_field, decrypt_field_v8, decrypt_field_v9, decrypt_field_dynamic,
    extract_text_stream, parse_text_strings, read_tianzheng,
};

fn dump_strings(title: &str, text: &[u8]) {
    let strings = parse_text_strings(text);
    println!("{title}: {} 个字符串", strings.len());
    for (i, s) in strings.iter().enumerate() {
        let units: Vec<u16> = s.encode_utf16().collect();
        // 只打印每个字符串前 12 个 code unit 的 hex
        let shown: Vec<String> = units.iter().take(12).map(|u| format!("{:04X}", u)).collect();
        let mut v9 = String::new();
        let mut v8 = String::new();
        let mut dyn_ = String::new();
        let mut old = String::new();
        if !units.is_empty() {
            v9 = format!("{:?}", String::from_utf8_lossy(&decrypt_field_v9(&units)));
            v8 = format!("{:?}", String::from_utf8_lossy(&decrypt_field_v8(&units)));
            dyn_ = format!("{:?}", String::from_utf8_lossy(&decrypt_field_dynamic(&units)));
            old = format!("{:?}", String::from_utf8_lossy(&decrypt_field(&units)));
        }
        println!(
            "  [{}] units={} {} {:?}\n      v9={} v8={} dyn={} old={}",
            i, units.len(), shown.join(" "), s, v9, v8, dyn_, old
        );
    }
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 先统计类名分布
    let mut class_count: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for e in &ta {
        *class_count.entry(e.dxf_class.as_str()).or_insert(0) += 1;
    }
    println!("=== 实体类分布（{} 实体）===", ta.len());
    for (c, n) in class_count.iter() {
        println!("  {} = {}", c, n);
    }
    println!();

    // dump 前 N 个文字类实体
    let targets = ["TCH_TEXT", "TCH_MTEXT", "cn:TDbText", "cn:TDbMText"];
    let mut dumped = 0;
    for e in &ta {
        if !targets.contains(&e.dxf_class.as_str()) {
            continue;
        }
        if dumped >= 5 {
            break;
        }
        println!(
            "===== {} {:X} raw={}B handle_bits={} graphic={}B =====",
            e.dxf_class, e.handle, e.raw_data.len(), e.handle_bits, e.graphic_data.len()
        );
        match extract_text_stream(&e.raw_data, e.handle_bits) {
            Some(t) => {
                // text 流原始 hex（前 64 字节）
                let hex: String = t.iter().take(64).map(|x| format!("{:02x}", x)).collect();
                println!("  text 流 {}B hex: {}", t.len(), hex);
                // UTF-16LE 前 16 个 code unit
                let mut units16: Vec<u16> = Vec::new();
                for c in t.chunks(2) {
                    if c.len() == 2 {
                        units16.push(u16::from_le_bytes([c[0], c[1]]));
                    }
                }
                let uhex: Vec<String> = units16.iter().take(16).map(|u| format!("{:04X}", u)).collect();
                println!("  前16 code unit: {}", uhex.join(" "));
                dump_strings("  字符串", &t);
            }
            None => println!("  (text 流定位失败)"),
        }
        dumped += 1;
    }
}
