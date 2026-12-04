//! 识别天正/建筑图纸里的图框，并自动选「含建筑」的图框。
//!
//! 用法：`cargo run -p cadcraft-cli --example frame_detect -- <图纸.dwg>`
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::{building_frame, title_frames, Space};

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    let frames = title_frames(&d, &Space::Model);
    println!("图框数: {}", frames.len());
    for (h, b) in &frames {
        println!("  {} : ({:.0},{:.0}) -> ({:.0},{:.0})", h.hex(), b.min.x, b.min.y, b.max.x, b.max.y);
    }
    if let Some((h, b)) = building_frame(&d, &Space::Model) {
        println!("含建筑图框: {} ({:.0},{:.0}) -> ({:.0},{:.0})", h.hex(), b.min.x, b.min.y, b.max.x, b.max.y);
    } else {
        println!("未找到含建筑图框");
    }
}
