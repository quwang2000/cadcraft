//! 输出 A2P/A3P 图框的完整范围（min + max），用于 --window 渲染。
//! 用法：cargo run -p cadcraft-cli --example dump_frames_full -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::{entity_bounds, EntityKind};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    let mut frames: Vec<(u64, String, f64, f64, f64, f64)> = Vec::new();
    for e in d.model.iter() {
        if let EntityKind::Insert(i) = &e.kind {
            let up = i.block.to_ascii_uppercase();
            if up.contains("A2") || up.contains("A3") {
                let b = entity_bounds(&d, e, 0);
                frames.push((e.handle.0, i.block.clone(), b.min.x, b.min.y, b.max.x, b.max.y));
            }
        }
    }
    frames.sort_by_key(|f| f.0);
    println!("=== {} 个图框（x0,y0,x1,y1）===", frames.len());
    for (h, name, x0, y0, x1, y1) in &frames {
        println!("{name} handle={h:X} window={x0:.0},{y0:.0},{x1:.0},{y1:.0}  size=({:.0}x{:.0})", x1 - x0, y1 - y0);
    }
}
