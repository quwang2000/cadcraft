use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_wall_segments_v8, extract_position_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut wall_n = 0; let mut text_n = 0;
    for e in &ta {
        if e.dxf_class == "TCH_WALL" && wall_n < 3 {
            let segs = extract_wall_segments_v8(&e.raw_data, e.handle_bits);
            println!("WALL {:X}: {} 段", e.handle, segs.len());
            for (i,s) in segs.iter().take(3).enumerate() {
                println!("  seg[{}] ({:.1},{:.1},{:.1}) -> ({:.1},{:.1},{:.1})", i, s.0,s.1,s.2,s.3,s.4,s.5);
            }
            wall_n += 1;
        }
        if e.dxf_class == "TCH_TEXT" && text_n < 3 {
            if let Some((x,y,z)) = extract_position_v9(&e.raw_data) {
                println!("TEXT {:X}: pos ({:.1},{:.1},{:.1})", e.handle, x,y,z);
            }
            text_n += 1;
        }
    }
}
