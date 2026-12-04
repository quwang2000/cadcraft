use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, graphic_records, extract_text_entities};
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut shown = 0;
    for e in &ta {
        if !cls.is_empty() && e.dxf_class != cls { continue; }
        if shown >= 3 { break; }
        shown += 1;
        let recs = graphic_records(&e.graphic_data);
        let t38 = extract_text_entities(&e.graphic_data);
        println!("===== {} {:X} graphic={}B records={} type38={} =====", e.dxf_class, e.handle, e.graphic_data.len(), recs.len(), t38.len());
        for t in t38.iter().take(2) {
            let c: String = t.text.chars().take(12).collect();
            println!("    type38 ({:.0},{:.0}) h={:.1} {c:?}", t.x, t.y, t.height);
        }
    }
}
