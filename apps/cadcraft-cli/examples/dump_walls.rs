use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            let segs = f.wall_segments_mm();
            let coords = f.coords_mm();
            if !segs.is_empty() || coords.len() > 1 {
                println!("{:X} coords={} 段={}", e.handle, coords.len(), segs.len());
                for s in segs.iter().take(3) { println!("   段 ({:.0},{:.0})->({:.0},{:.0})", s.0,s.1,s.3,s.4); }
            }
        }
    }
}
