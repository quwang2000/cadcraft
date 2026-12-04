//! dump 天正实体 text 流的解密后完整序列（含坐标 X/Y 定位）。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_raw -- <图纸.dwg> [类名]
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{decrypt_v9_str, extract_text_stream, parse_text_strings, read_tianzheng};

fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    } else {
        s.to_string()
    }
}

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let cls: Vec<String> = args.collect();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut shown = 0usize;
    for e in &ta {
        if !cls.is_empty() && !cls.iter().any(|c| e.dxf_class.eq_ignore_ascii_case(c)) {
            continue;
        }
        let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue };
        let strings = parse_text_strings(&text);
        println!("=== {} handle={:X} 共 {} 串 ===", e.dxf_class, e.handle, strings.len());
        for (i, s) in strings.iter().enumerate() {
            let dec = decrypt_v9_str(s)
                .map(|v| String::from_utf8_lossy(&v).into_owned())
                .map(|d| format!("=> {d}"));
            match dec {
                Some(d) => println!("  [{i:2}] 密文={} {d}", short(s, 16)),
                None => println!("  [{i:2}] 明文={}", short(s, 60)),
            }
        }
        shown += 1;
        if shown >= 3 {
            break;
        }
    }
}
