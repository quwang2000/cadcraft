use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, extract_text_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        for t in extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class) {
            println!("TCH_TEXT {:X}: ({:.1},{:.1}) h={:.1} rot={:.4} {:?}", e.handle, t.x, t.y, t.height, t.rotation, t.text.chars().take(20).collect::<String>());
            n += 1;
            if n >= 8 { return; }
        }
    }
    println!("（无 TCH_TEXT）");
}
