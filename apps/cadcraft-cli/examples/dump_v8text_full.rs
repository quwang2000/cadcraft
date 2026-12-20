//! 验证 read_tdb_text_full 对 V8(大通湖) TCH_TEXT 的实际输出：内容/位置/字高/旋转/对齐。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader, extract_position_v9};

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" {
            continue;
        }
        println!("===== TCH_TEXT {:X} raw={}B =====", e.handle, e.raw_data.len());
        // extract_position_v9 直接读位置（含版本<17 raw double 分支）
        if let Some((px, py, pz)) = extract_position_v9(&e.raw_data) {
            println!("  extract_position_v9 = ({:.3}, {:.3}, {:.3})", px, py, pz);
        } else {
            println!("  extract_position_v9 = None");
        }
        // read_tdb_text_full
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits).unwrap();
        println!("  version={} field_version={}", r.version, r.field_version);
        let texts = r.read_tdb_text_full(&e.dxf_class);
        for (i, t) in texts.iter().enumerate() {
            println!(
                "  text[{}]: content={:?} pos=({:.3},{:.3},{:.3}) h={:.4} rot={:.4} align={} ls={:.4} pw={:.4}",
                i, t.content, t.position.0, t.position.1, t.position.2, t.height, t.rotation, t.alignment, t.line_spacing, t.page_width
            );
        }
    }
}
