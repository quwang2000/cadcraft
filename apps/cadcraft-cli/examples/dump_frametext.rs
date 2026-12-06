use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_doc::{entity_bounds, EntityKind};
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).unwrap();
    // 图框范围（A2/A3 INSERT）
    let mut frames: Vec<(String, f64, f64, f64, f64)> = Vec::new();
    for e in d.model.iter() {
        if let EntityKind::Insert(i) = &e.kind {
            let up = i.block.to_ascii_uppercase();
            if up.contains("A2") || up.contains("A3") {
                let b = entity_bounds(&d, e, 0);
                frames.push((i.block.clone(), b.min.x, b.min.y, b.max.x, b.max.y));
            }
        }
    }
    frames.sort_by(|a,b| a.1.partial_cmp(&b.1).unwrap());
    // 文字
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !f.guid.contains("89F08ED8") { continue; }
        let x = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let y = f.tail_fields.iter().filter_map(|s| s.parse::<f64>().ok()).filter(|v| v.abs()>1e14).map(|v| v/549755813888.0).next().unwrap_or(0.0);
        // 找文字所在图框（X 落在哪个图框范围）
        let frame = frames.iter().find(|(_, fx0,_,fx1,_)| x >= *fx0 && x <= *fx1);
        let (fname, _, fy0, _, _) = frame.cloned().unwrap_or(("?".into(), 0.0, 0.0, 0.0, 0.0));
        println!("{} {:X} X={:8.1} 局部Y={:8.1} 图框={} 图框y0={:.0} => 模型Y={:.1}", e.dxf_class, e.handle, x, y, fname, fy0, fy0 + y);
        shown += 1; if shown >= 15 { break; }
    }
}
