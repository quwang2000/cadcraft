//! 对比「proxy type38 绝对坐标」vs「raw_data fixed/tail 字段」，确定坐标编码。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_corr -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_text_entities, parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut shown = 0usize;
    for e in &ta {
        let gtexts = extract_text_entities(&e.graphic_data);
        if gtexts.is_empty() {
            continue;
        }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue };
        println!("=== {} handle={:X} ===", e.dxf_class, e.handle);
        for t in gtexts.iter().take(3) {
            let c: String = t.text.chars().take(12).collect();
            let bx = t.x * 68_719_476_736.0;
            let by = t.y * 68_719_476_736.0;
            println!("  proxy ({:.0},{:.0}) h={:.1} {c:?}", t.x, t.y, t.height);
            println!("    ×2^36 = {bx:.4} , {by:.4}");
        }
        println!("  fixed({}): {:?}", f.fixed_fields.len(), f.fixed_fields);
        println!("  tail({}):  {:?}", f.tail_fields.len(), f.tail_fields);
        shown += 1;
        if shown >= 6 {
            break;
        }
    }
}
