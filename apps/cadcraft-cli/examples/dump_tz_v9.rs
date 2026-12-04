//! dump 真正格式（extract_text_v9 + wall_segments_mm）的坐标，定位「堆到一条带」。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_v9 -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_text_entities, extract_text_v9, parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 统计 graphic_data 长度分布（区分 proxy / 真正格式）
    let mut glen = std::collections::BTreeMap::new();
    for e in &ta {
        let k = match e.graphic_data.len() {
            0 => "0".to_string(),
            l if l <= 8 => "<=8".to_string(),
            l if l <= 100 => "9-100".to_string(),
            l if l <= 1000 => "101-1000".to_string(),
            _ => ">1000".to_string(),
        };
        *glen.entry(k).or_insert(0usize) += 1;
    }
    println!("=== graphic_data 长度分布（{ta} 个实体）===", ta = ta.len());
    for (k, v) in &glen {
        println!("  {k}: {v}");
    }

    // extract_text_v9 的坐标（真正格式文字）
    let mut vx = (f64::INFINITY, f64::NEG_INFINITY);
    let mut vy = (f64::INFINITY, f64::NEG_INFINITY);
    let mut nv = 0usize;
    let mut v9_examples: Vec<(String, f64, f64, String)> = Vec::new();
    let mut nan_inf = 0usize;
    for e in &ta {
        for t in extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class) {
            if !t.x.is_finite() || !t.y.is_finite() {
                nan_inf += 1;
                continue;
            }
            vx.0 = vx.0.min(t.x);
            vx.1 = vx.1.max(t.x);
            vy.0 = vy.0.min(t.y);
            vy.1 = vy.1.max(t.y);
            nv += 1;
            if v9_examples.len() < 12 {
                let c: String = t.text.chars().take(10).collect();
                v9_examples.push((e.dxf_class.clone(), t.x, t.y, c));
            }
        }
    }
    println!("\n=== extract_text_v9 文字 {nv} 个（NaN/Inf {nan_inf}）===");
    println!("X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", vx.0, vx.1, vy.0, vy.1);
    for (c, x, y, t) in &v9_examples {
        println!("  {c}: ({x:.0},{y:.0}) {t:?}");
    }

    // wall_segments_mm 的坐标（真正格式墙）
    let mut wx = (f64::INFINITY, f64::NEG_INFINITY);
    let mut wy = (f64::INFINITY, f64::NEG_INFINITY);
    let mut nw = 0usize;
    for e in &ta {
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            for (x1, y1, _, x2, y2, _) in f.wall_segments_mm() {
                wx.0 = wx.0.min(x1).min(x2);
                wx.1 = wx.1.max(x1).max(x2);
                wy.0 = wy.0.min(y1).min(y2);
                wy.1 = wy.1.max(y1).max(y2);
                nw += 1;
            }
        }
    }
    println!("\n=== wall_segments_mm 线段 {nw} 个 ===");
    if nw > 0 {
        println!("X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", wx.0, wx.1, wy.0, wy.1);
    }

    // 对比 proxy（extract_text_entities）坐标
    let mut px = (f64::INFINITY, f64::NEG_INFINITY);
    let mut py = (f64::INFINITY, f64::NEG_INFINITY);
    let mut np = 0usize;
    for e in &ta {
        for t in extract_text_entities(&e.graphic_data) {
            px.0 = px.0.min(t.x);
            px.1 = px.1.max(t.x);
            py.0 = py.0.min(t.y);
            py.1 = py.1.max(t.y);
            np += 1;
        }
    }
    println!("\n=== extract_text_entities（proxy type 38）文字 {np} 个 ===");
    println!("X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", px.0, px.1, py.0, py.1);
}
