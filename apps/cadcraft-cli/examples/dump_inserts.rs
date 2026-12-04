//! dump 模型空间的图框块参照（A2P/A3P 等），按 X 坐标排序。
//! 用法：cargo run -p cadcraft-cli --example dump_inserts -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::{entity_bounds, EntityKind};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    let mut ins = Vec::new();
    for e in d.model.iter() {
        if let EntityKind::Insert(i) = &e.kind {
            let up = i.block.to_ascii_uppercase();
            if up.contains("A2") || up.contains("A3") || up.contains("图框") || up.contains("TITLE") || up.contains("FRAME") {
                let b = entity_bounds(&d, e, 0);
                ins.push((i.block.clone(), i.insert.x, i.insert.y, b.min.x, b.min.y, b.max.x, b.max.y));
            }
        }
    }
    ins.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    println!("图框块参照 {} 个（按 X 排序）：", ins.len());
    for (name, ix, iy, x0, y0, x1, y1) in &ins {
        println!("  {name:14} insert=({ix:.0},{iy:.0}) bounds=({x0:.0},{y0:.0})->({x1:.0},{y1:.0})  w={:.0} h={:.0}", x1 - x0, y1 - y0);
    }
}
