use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_entities};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_MTEXT" { continue; }
        // 找 3AAC9(一) 和 3AAD5(二)
        if e.handle == 0x3AAC9 || e.handle == 0x3AAD5 || e.handle == 0x3AADC {
            let t38 = extract_text_entities(&e.graphic_data);
            println!("handle={:X} graphic_data={}B type38文字数={} raw_data={}B",
                e.handle, e.graphic_data.len(), t38.len(), e.raw_data.len());
            for t in t38.iter().take(2) {
                println!("  type38: x={:.1} y={:.1} h={:.1} txt={:?}", t.x, t.y, t.height, t.text.chars().take(15).collect::<String>());
            }
        }
    }
}
