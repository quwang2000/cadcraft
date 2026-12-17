use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_wall_segments};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 2 { break; }
        println!("=== WALL {:X} graphic_data={}B ===", e.handle, e.graphic_data.len());
        for (i, chunk) in e.graphic_data.chunks(16).enumerate() {
            println!("  {:04x}: {}", i*16, chunk.iter().map(|x| format!("{:02x}", x)).collect::<Vec<_>>().join(" "));
        }
        let segs = extract_wall_segments(&e.graphic_data);
        println!("  extract_wall_segments: {} 段", segs.len());
        for s in &segs { println!("    ({:.2},{:.2},{:.2}) -> ({:.2},{:.2},{:.2})", s.0,s.1,s.2,s.3,s.4,s.5); }
        n += 1;
    }
}
