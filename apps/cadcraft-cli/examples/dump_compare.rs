//! 对比报存格式(type38) vs 真正格式(fixed字段)的同内容文字坐标，反推真正格式 Y。
use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{extract_text_entities, read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let mut args = env::args(); args.next();
    let p_proxy = PathBuf::from(args.next().unwrap());   // 报存格式
    let p_v9 = PathBuf::from(args.next().unwrap());      // 真正格式
    let b1 = fs::read(&p_proxy).unwrap();
    let b2 = fs::read(&p_v9).unwrap();
    let ta1 = read_tianzheng(&b1).unwrap();
    let ta2 = read_tianzheng(&b2).unwrap();
    // 报存格式：type38 文字 (x,y,text)
    let mut proxy_texts: Vec<(f64,f64,String)> = Vec::new();
    for e in &ta1 {
        for t in extract_text_entities(&e.graphic_data) {
            proxy_texts.push((t.x, t.y, t.text.clone()));
        }
    }
    // 真正格式：fixed[0]=X, fixed[3]=?, text
    let mut v9_texts: Vec<(f64,f64,f64,f64,String)> = Vec::new();
    for e in &ta2 {
        let up = e.dxf_class.to_ascii_uppercase();
        if !up.contains("TEXT") && !up.contains("MTEXT") { continue; }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            let content = f.named_fields.iter().find(|(n,_)| !n.is_empty() && !n.starts_with("T20")).map(|(n,_)| n.clone()).unwrap_or_default();
            if content.is_empty() || content == "-" { continue; }
            let x = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(f64::NAN);
            let f1 = f.fixed_fields.get(1).and_then(|s| s.parse::<f64>().ok()).unwrap_or(f64::NAN);
            let f3 = f.fixed_fields.get(3).and_then(|s| s.parse::<f64>().ok()).unwrap_or(f64::NAN);
            v9_texts.push((x, f1, f3, 0.0, content));
        }
    }
    println!("报存文字 {} 个，真正文字 {} 个\n", proxy_texts.len(), v9_texts.len());
    // 按内容匹配（精确 + 前缀）
    let mut matched = 0;
    for (px, py, pt) in &proxy_texts {
        for (vx, vf1, vf3, _, vt) in &v9_texts {
            if pt == vt || (pt.len() >= 2 && vt.len() >= 2 && pt.starts_with(vt.as_str())) {
                println!("  内容={pt:?}");
                println!("    报存 (x,y)=({px:.1},{py:.1})");
                println!("    真正 fixed[0]={vx:.1}  fixed[1]={vf1:.6}  fixed[3]={vf3:.1}");
                matched += 1;
                if matched >= 20 { println!("..."); return; }
                break;
            }
        }
    }
    if matched == 0 { println!("  无内容重叠"); }
}
