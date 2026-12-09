//! 诊断：dump 图纸天正文字的样式映射（style_id → STYLE 名 → font/big_font），
//! 用于定位「中文过大/英文缩小」的字体根因。
//! 用法：cargo run -p cadcraft-cli --example dump_font -- <图纸.dwg> [cls过滤]
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_text_entities, extract_text_v9, read_text_styles, read_tianzheng, tianzheng_style_name};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let cls_filter = env::args().nth(2).unwrap_or_default().to_ascii_uppercase();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let styles = read_text_styles(&bytes);
    println!("=== STYLE 表 ===");
    for (n, s) in &styles {
        println!("  {} font={:?} big={:?} hscale={}", n, s.font, s.big_font, s.height_scale);
    }

    let mut shown = 0;
    for e in &ta {
        let up = e.dxf_class.to_ascii_uppercase();
        if !cls_filter.is_empty() && up != cls_filter {
            continue;
        }
        let style_name = tianzheng_style_name(&e.dxf_class);
        let mut texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        let mut from_type38 = false;
        if texts.is_empty() {
            from_type38 = true;
            texts = extract_text_entities(&e.graphic_data);
        }
        if texts.is_empty() {
            continue;
        }
        let s = styles.get(style_name);
        let (fo, bg, hs) = s.map_or(("?", "?", 0.0), |s| (s.font.as_str(), s.big_font.as_str(), s.height_scale));
        println!("\n[{}] {:X}  {}文字  →样式 {}  font={:?} big={:?} hscale={}", e.dxf_class, e.handle, if from_type38 { "type38" } else { "V9" }, style_name, fo, bg, hs);
        for t in texts.iter().take(4) {
            println!("  \"{}\"  h={:.1}", t.text.chars().take(18).collect::<String>(), t.height);
        }
        shown += 1;
        if shown >= 60 {
            println!("\n...(截断)");
            break;
        }
    }
}
