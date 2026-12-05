//! dump 各类符号实体（TDbSymbWithText 系）的 fixed[0] + tail 坐标大数（÷2^36 和 ÷2^39 对比）。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_sym -- <图纸.dwg>
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 按类统计：fixed[0] 范围 + tail 坐标大数（÷2^36 / ÷2^39 范围）
    let mut by_class: BTreeMap<String, (usize, Vec<f64>, Vec<f64>)> = BTreeMap::new();
    for e in &ta {
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue };
        // 只统计含文字（named 非空）的实体
        let has_text = f.named_fields.iter().any(|(n, _)| !n.is_empty() && !n.starts_with("T20"));
        if !has_text { continue; }
        let entry = by_class.entry(e.dxf_class.clone()).or_insert((0, Vec::new(), Vec::new()));
        entry.0 += 1;
        if let Some(x) = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()) {
            entry.1.push(x);
        }
        for s in &f.tail_fields {
            if let Ok(v) = s.parse::<f64>() {
                if v.abs() > 1e14 {
                    entry.2.push(v);
                }
            }
        }
    }
    for (cls, (n, xs, bigs)) in &by_class {
        let xr = (xs.iter().cloned().fold(f64::INFINITY, f64::min), xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let b36 = (bigs.iter().map(|v| v / 2f64.powi(36)).fold(f64::INFINITY, f64::min),
                   bigs.iter().map(|v| v / 2f64.powi(36)).fold(f64::NEG_INFINITY, f64::max));
        let b39 = (bigs.iter().map(|v| v / 2f64.powi(39)).fold(f64::INFINITY, f64::min),
                   bigs.iter().map(|v| v / 2f64.powi(39)).fold(f64::NEG_INFINITY, f64::max));
        println!("{:22} 含文字={:3} fixed[0]={:.0}~{:.0}mm  tail大数÷2^36={:.0}~{:.0}mm  ÷2^39={:.0}~{:.0}mm",
            cls, n, xr.0, xr.1, b36.0, b36.1, b39.0, b39.1);
    }
}
