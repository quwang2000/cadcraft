use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_column_poly_v8, extract_position_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let poly = extract_column_poly_v8(&e.raw_data, e.handle_bits);
        let sz = poly.map(|p| {
            let x0 = p.iter().map(|v|v.0).fold(f64::INFINITY,f64::min);
            let x1 = p.iter().map(|v|v.0).fold(f64::NEG_INFINITY,f64::max);
            let y0 = p.iter().map(|v|v.1).fold(f64::INFINITY,f64::min);
            let y1 = p.iter().map(|v|v.1).fold(f64::NEG_INFINITY,f64::max);
            (x1-x0, y1-y0)
        });
        let (w,h) = sz.unwrap_or((0.0,0.0));
        if w > 600.0 || h > 600.0 {
            println!("异常 {:X}: 柱心={:?} 截面=({:.0}x{:.0})", e.handle, pos.map(|(x,y,_)|(x,y)), w, h);
        }
    }
}
