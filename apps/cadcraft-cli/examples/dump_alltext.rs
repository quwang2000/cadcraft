use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, extract_text_entities};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 统计所有 TCH_MTEXT / TCH_TEXT / cn:TDbMText 的坐标来源
    println!("=== 多行文字（TCH_MTEXT + cn:TDbMText）===");
    let mut v9_neg = 0; let mut v9_pos = 0; let mut old = 0; let mut proxy = 0; let mut noparse = 0;
    for e in &ta {
        let is_mtext = e.dxf_class.contains("MTEXT") || e.dxf_class == "TCH_MTEXT";
        if !is_mtext { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { noparse += 1; continue; };
        let x = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(f64::NAN);
        let is_v9 = f.guid.contains("89F08ED8");
        // type38 文字（proxy）
        let t38 = extract_text_entities(&e.graphic_data);
        if is_v9 {
            if x < 0.0 { v9_neg += 1; } else { v9_pos += 1; }
        } else {
            old += 1;
        }
        if x.is_finite() {
            println!("  {} {:X} guid={} X={:.0} type38文字={}个", e.dxf_class, e.handle, &f.guid[..f.guid.len().min(20)], x, t38.len());
        }
    }
    println!("\n统计: V9负X={} V9正X={} 老版={} 无parse={}", v9_neg, v9_pos, old, noparse);
}
