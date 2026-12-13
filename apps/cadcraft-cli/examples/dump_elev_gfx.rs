//! 诊断：dump TCH_ELEVATION 标高符号的 graphic_data 图元（找三角形/引线是哪个 type）。
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::{extract_text_entities, graphic_records, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_ELEVATION" && e.dxf_class != "cn:TDbSymbElevation" {
            continue;
        }
        println!("=== {} h={:X} gfx_len={} ===", e.dxf_class, e.handle, e.graphic_data.len());
        if e.graphic_data.len() <= 8 {
            println!("  (无 proxy graphics，字段流格式)");
            shown += 1;
            if shown >= 3 { break; }
            continue;
        }
        let recs = graphic_records(&e.graphic_data);
        for (t, data) in &recs {
            // 每个 record：type + 前几个 f64
            let f: Vec<f64> = (0..data.len().min(40)).step_by(8).map(|o| f64::from_le_bytes(data[o..o+8].try_into().unwrap())).collect();
            println!("  type{} len={} f64={:?}", t, data.len(), f);
        }
        // 文字
        for tx in extract_text_entities(&e.graphic_data).iter().take(2) {
            println!("  text ({:.1},{:.1}) h={:.1} {:?}", tx.x, tx.y, tx.height, tx.text);
        }
        shown += 1;
        if shown >= 5 { break; }
    }
}
