use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_wall_segments_v8};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" || e.handle != 0x59E { continue; }
        let segs = extract_wall_segments_v8(&e.raw_data, e.handle_bits);
        println!("墙 {:X}: {} 段双线", e.handle, segs.len());
        for (i, (x1,y1,_,x2,y2,_)) in segs.iter().enumerate() {
            println!("  [{i}] ({x1:.2},{y1:.2}) -> ({x2:.2},{y2:.2})");
        }
        break;
    }
}
