//! 诊断 TDbDimension2 尺寸线/尺寸界线几何（dimension_segments 输出）。
use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_DIMENSION2") {
        if n >= 5 { break; }
        n += 1;
        let f = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
            .as_mut().and_then(|r| r.read_tdb_dimension2());
        let Some(f) = f else { println!("{:X} read fail", e.handle); continue; };
        println!("{:X} pos=({:.1},{:.1}) angle={:.4} d2dl={:.3} scale={} nseg={} total={:.1}",
            e.handle, f.position.0, f.position.1, f.angle, f.dist2dimline, f.scale, f.segments.len(),
            f.segments.iter().sum::<f64>());
        let segs = f.dimension_segments();
        for (i, (x1,y1,x2,y2)) in segs.iter().enumerate() {
            let tag = if i == 0 { "dimline" } else { "ext" };
            println!("    [{i} {tag}] ({x1:.1},{y1:.1}) -> ({x2:.1},{y2:.1}) len={:.1}",
                ((x2-x1).powi(2)+(y2-y1).powi(2)).sqrt());
        }
    }
}
