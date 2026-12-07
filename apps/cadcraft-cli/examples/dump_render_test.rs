use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, extract_text_v9, extract_position_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let cls_filter = env::args().nth(2).unwrap_or_default();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        let up = e.dxf_class.to_ascii_uppercase();
        let is_target = up == "TCH_TEXT" || up == "TCH_MTEXT" || up.contains("COMPOSING") || up.contains("MULTILEADER");
        if !is_target { continue; }
        if !cls_filter.is_empty() && up != cls_filter.to_ascii_uppercase() { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let texts = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        if pos.is_none() && texts.is_empty() { continue; }
        println!("{} {:X} 位置点={:?}", e.dxf_class, e.handle, pos.map(|(x,y,z)| format!("({:.1},{:.1},{:.1})", x,y,z)));
        for t in texts.iter().take(3) {
            println!("   文字: ({:.1},{:.1}) h={:.1} rot={:.3} {:?}", t.x, t.y, t.height, t.rotation, t.text.chars().take(24).collect::<String>());
        }
        shown += 1;
        if shown >= 25 { break; }
    }
}
