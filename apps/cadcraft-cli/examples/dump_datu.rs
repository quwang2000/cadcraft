use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap_or_default();
    println!("天正实体总数={}", ta.len());
    let mut by_type: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut gfx_empty = 0; let mut raw_empty = 0;
    for e in &ta {
        *by_type.entry(e.dxf_class.clone()).or_insert(0) += 1;
        if e.graphic_data.len() <= 8 { gfx_empty += 1; }
        if e.raw_data.is_empty() { raw_empty += 1; }
    }
    for (k, v) in by_type.iter().take(30) { println!("  {} x{}", k, v); }
    println!("graphic_data 空(≤8B)={}/{}，raw_data 空={}/{}", gfx_empty, ta.len(), raw_empty, ta.len());
    // 看第一个墙/标注/轴号的字段
    for e in ta.iter().take(3) {
        println!("=== {:X} {} gfx={}B raw={}B ===", e.handle, e.dxf_class, e.graphic_data.len(), e.raw_data.len());
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  fixed={:?} named={:?} tail_len={}", f.fixed_fields, f.named_fields.iter().take(5).collect::<Vec<_>>(), f.tail_fields.len());
        } else if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            println!("  text流前200字节={:?}", &t[..t.len().min(200)]);
        }
    }
}
