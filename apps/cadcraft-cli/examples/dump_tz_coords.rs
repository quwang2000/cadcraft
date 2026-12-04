//! dump 天正实体的几何坐标范围（墙线段/圆/文字），定位「坐标堆到一条带」。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_coords -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_text_entities, extract_wall_segments, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut sx = (f64::INFINITY, f64::NEG_INFINITY);
    let mut sy = (f64::INFINITY, f64::NEG_INFINITY);
    let mut nseg = 0usize;
    let mut seg_examples: Vec<(String, f64, f64, f64, f64)> = Vec::new();
    for e in &ta {
        for (x1, y1, _, x2, y2, _) in extract_wall_segments(&e.graphic_data) {
            sx.0 = sx.0.min(x1).min(x2);
            sx.1 = sx.1.max(x1).max(x2);
            sy.0 = sy.0.min(y1).min(y2);
            sy.1 = sy.1.max(y1).max(y2);
            nseg += 1;
            if seg_examples.len() < 8 {
                seg_examples.push((e.dxf_class.clone(), x1, y1, x2, y2));
            }
        }
    }
    println!("墙线段 {nseg} 个：X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", sx.0, sx.1, sy.0, sy.1);
    for (c, x1, y1, x2, y2) in &seg_examples {
        println!("  {c}: ({x1:.0},{y1:.0})->({x2:.0},{y2:.0})");
    }

    let mut tx = (f64::INFINITY, f64::NEG_INFINITY);
    let mut ty = (f64::INFINITY, f64::NEG_INFINITY);
    let mut ntext = 0usize;
    let mut text_examples: Vec<(String, f64, f64, f64, String)> = Vec::new();
    for e in &ta {
        for t in extract_text_entities(&e.graphic_data) {
            tx.0 = tx.0.min(t.x);
            tx.1 = tx.1.max(t.x);
            ty.0 = ty.0.min(t.y);
            ty.1 = ty.1.max(t.y);
            ntext += 1;
            if text_examples.len() < 10 {
                let v: String = t.text.chars().take(12).collect();
                text_examples.push((e.dxf_class.clone(), t.x, t.y, t.height, v));
            }
        }
    }
    println!("\n文字 {ntext} 个：X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", tx.0, tx.1, ty.0, ty.1);
    for (c, x, y, h, v) in &text_examples {
        println!("  {c}: ({x:.0},{y:.0}) h={h:.1} {v:?}");
    }
}
