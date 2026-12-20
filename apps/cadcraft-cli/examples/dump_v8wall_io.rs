use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_wall_segments, extract_wall_segments_v8, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 3 { break; }
        let s1 = extract_wall_segments(&e.graphic_data);
        let s2 = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits).map(|f| f.wall_segments_mm()).unwrap_or_default();
        let s3 = extract_wall_segments_v8(&e.raw_data, e.handle_bits);
        println!("WALL {:X}: 第1步(proxy graphic)={} 第2步(wall_segments_mm)={} 第3步(v8)={}", e.handle, s1.len(), s2.len(), s3.len());
        if !s3.is_empty() { println!("  v8 seg[0]=({:.1},{:.1},{:.1})->({:.1},{:.1},{:.1})", s3[0].0,s3[0].1,s3[0].2,s3[0].3,s3[0].4,s3[0].5); }
        if !s2.is_empty() { println!("  mm seg[0]=({:.1},{:.1},{:.1})->({:.1},{:.1},{:.1})", s2[0].0,s2[0].1,s2[0].2,s2[0].3,s2[0].4,s2[0].5); }
        n += 1;
    }
}
