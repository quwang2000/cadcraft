use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_ELEVATION" { continue; }
        if n >= 6 { break; }
        let ts = extract_text_v9(&e.raw_data, e.handle_bits, "TCH_ELEVATION");
        println!("{:X} 文字数={}", e.handle, ts.len());
        for t in &ts { println!("   ({:.1},{:.1}) h={:.2} text={:?}", t.x, t.y, t.height, t.text); }
        n += 1;
    }
}
