use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_floor_poly_v8};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if !matches!(e.dxf_class.as_str(), "TCH_APRON" | "TCH_ASCENT" | "TCH_SLAB" | "TCH_STEP") { continue; }
        let p = extract_floor_poly_v8(&e.raw_data, e.handle_bits);
        match p {
            Some(v) => {
                let xs: Vec<f64> = v.iter().map(|t| t.0).collect();
                let ys: Vec<f64> = v.iter().map(|t| t.1).collect();
                let x0 = xs.iter().cloned().fold(f64::INFINITY, f64::min);
                let x1 = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let y0 = ys.iter().cloned().fold(f64::INFINITY, f64::min);
                let y1 = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                println!("{} {:X}: {}顶点 X[{x0:.0},{x1:.0}] Y[{y0:.0},{y1:.0}] 尺寸 {}x{}", e.dxf_class, e.handle, v.len(), (x1-x0) as i64, (y1-y0) as i64);
            }
            None => println!("{} {:X}: None", e.dxf_class, e.handle),
        }
    }
}
