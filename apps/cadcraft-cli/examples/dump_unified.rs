//! 验证统一 TianzhengReader 字段表：对比 read_tdb_text 与碎片化 extract_text_v9 的输出。
//! 用法：cargo run -p cadcraft-cli --example dump_unified -- <图纸.dwg>
use std::env;
use std::path::PathBuf;

use craft_dwg::tianzheng::{decrypt_v9_str, extract_text_stream, extract_text_v9, parse_text_strings, read_tianzheng, TianzhengReader};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut text_count = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_TEXT") && !e.dxf_class.eq_ignore_ascii_case("cn:TDbText") {
            continue;
        }
        if text_count >= 5 {
            break;
        }
        // 统一 reader
        let r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits);
        let ver = r.as_ref().map(|r| r.version);
        let unified = r.and_then(|mut r| r.read_tdb_text());
        // 碎片化 extract
        let old = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        println!("=== TDbText h={:X} 版本byte={:?} raw={}B handle_bits={} ===", e.handle, ver, e.raw_data.len(), e.handle_bits);
        let ts = extract_text_stream(&e.raw_data, e.handle_bits);
        println!("  extract_text_stream: {}", if ts.is_some() { "Some" } else { "None" });
        if let Some(t) = &ts {
            let strings = parse_text_strings(t);
            println!("  text流字符串({}) 前15:", strings.len());
            for (i, s) in strings.iter().take(15).enumerate() {
                let d = decrypt_v9_str(s).map(|b| String::from_utf8_lossy(&b).into_owned());
                println!("    [{}] {:?} -> {:?}", i, s.chars().take(24).collect::<String>(), d);
            }
        }
        if let Some(f) = &unified {
            println!("  统一reader: 内容={:?} 位置=({:.1},{:.1},{:.1}) 字高={:.3} 旋转={:.4} 样式ID={:X}",
                f.content, f.position.0, f.position.1, f.position.2, f.height, f.rotation, f.style_id);
        } else {
            println!("  统一reader: None");
        }
        for t in old.iter().take(1) {
            println!("  旧extract: 内容={:?} 位置=({:.1},{:.1}) 字高={:.3} 旋转={:.4} 样式ID={:X}",
                t.text, t.x, t.y, t.height, t.rotation, t.style_id);
        }
        text_count += 1;
    }
    println!("共 {} 个 TDbText", text_count);
}
