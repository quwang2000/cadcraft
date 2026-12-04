//! 验证「实体 handle 顺序 ↔ 图框顺序」的对应，确定图框归属。
//! 用法：cargo run -p cadcraft-cli --example dump_frame_map -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::{entity_bounds, EntityKind};
use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    // 图框 INSERT（A2P/A3P），按 handle 排序
    let mut frames: Vec<(u64, String, f64, f64)> = Vec::new();
    for e in d.model.iter() {
        if let EntityKind::Insert(i) = &e.kind {
            let up = i.block.to_ascii_uppercase();
            if up.contains("A2") || up.contains("A3") {
                let b = entity_bounds(&d, e, 0);
                frames.push((e.handle.0, i.block.clone(), b.min.x, b.min.y));
            }
        }
    }
    frames.sort_by_key(|f| f.0);
    println!("=== 图框（按 handle 排序，{} 个）===", frames.len());
    for (h, name, x, y) in &frames {
        println!("  handle={h:X} {name} min=({x:.0},{y:.0})");
    }

    // 天正实体（真正格式，graphic_data 空），按 handle 排序，取 fixed[0]/fixed[3]
    let ta = read_tianzheng(&bytes).unwrap();
    let mut tz: Vec<(u64, String, f64, f64)> = Vec::new();
    for e in &ta {
        if e.graphic_data.len() > 8 {
            continue; // 报存格式（proxy）
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            let x = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
            let y = f.fixed_fields.get(3).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
            tz.push((e.handle, e.dxf_class.clone(), x, y));
        }
    }
    tz.sort_by_key(|t| t.0);
    println!("\n=== 天正实体（真正格式，按 handle 排序，{} 个）===", tz.len());
    for (h, cls, x, y) in &tz {
        // 判断落在哪个图框 handle 区间
        let frame_idx = frames.iter().position(|(fh, _, _, _)| *fh > *h).unwrap_or(frames.len());
        println!("  handle={h:X} {cls:20} 相对=({x:.0},{y:.0})  → 图框[{frame_idx}]");
    }
}
