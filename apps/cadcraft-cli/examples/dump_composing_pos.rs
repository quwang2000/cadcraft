//! 对比做法引注(TDbSymbComposing) 的位置点：extract_position_v9 vs 精确 main 流
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{extract_position_v9, read_tianzheng, extract_text_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        println!("TCH_COMPOSING h={:X} 位置点={:?}", e.handle, pos);
        for t in texts.iter().take(2) {
            println!("  text=({:.1},{:.1}) {:?}", t.x, t.y, t.text);
        }
    }
}
