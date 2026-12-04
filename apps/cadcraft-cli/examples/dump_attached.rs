//! dump attach_tianzheng 后的天正实体坐标（texts/segments），验证图框变换。
//! 用法：cargo run -p cadcraft-cli --example dump_attached -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::EntityKind;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    let mut tx = (f64::INFINITY, f64::NEG_INFINITY);
    let mut ty = (f64::INFINITY, f64::NEG_INFINITY);
    let mut ntext = 0usize;
    let mut sx = (f64::INFINITY, f64::NEG_INFINITY);
    let mut sy = (f64::INFINITY, f64::NEG_INFINITY);
    let mut nseg = 0usize;
    let mut examples: Vec<(String, f64, f64, String)> = Vec::new();

    for e in d.model.iter() {
        if let EntityKind::Tianzheng(t) = &e.kind {
            for x in &t.texts {
                tx.0 = tx.0.min(x.x);
                tx.1 = tx.1.max(x.x);
                ty.0 = ty.0.min(x.y);
                ty.1 = ty.1.max(x.y);
                ntext += 1;
                if examples.len() < 12 && !t.class_name.starts_with("cn:") {
                    let c: String = x.text.chars().take(12).collect();
                    examples.push((t.class_name.clone(), x.x, x.y, c));
                }
            }
            for (x1, y1, _, x2, y2, _) in &t.segments {
                sx.0 = sx.0.min(*x1).min(*x2);
                sx.1 = sx.1.max(*x1).max(*x2);
                sy.0 = sy.0.min(*y1).min(*y2);
                sy.1 = sy.1.max(*y1).max(*y2);
                nseg += 1;
            }
        }
    }
    println!("=== attach 后天正文字 {ntext} 个 ===");
    println!("X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", tx.0, tx.1, ty.0, ty.1);
    for (c, x, y, t) in &examples {
        println!("  {c}: ({x:.0},{y:.0}) {t:?}");
    }
    println!("\n=== attach 后天正线段 {nseg} 个 ===");
    if nseg > 0 {
        println!("X [{:.0}, {:.0}]  Y [{:.0}, {:.0}]", sx.0, sx.1, sy.0, sy.1);
    }
}
