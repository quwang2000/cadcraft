use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_column_poly_v8, extract_floor_poly_v8, extract_position_v9};
fn size(p: &[(f64,f64,f64)]) -> (f64, f64) {
    let x0 = p.iter().map(|v|v.0).fold(f64::INFINITY,f64::min);
    let x1 = p.iter().map(|v|v.0).fold(f64::NEG_INFINITY,f64::max);
    let y0 = p.iter().map(|v|v.1).fold(f64::INFINITY,f64::min);
    let y1 = p.iter().map(|v|v.1).fold(f64::NEG_INFINITY,f64::max);
    (x1-x0, y1-y0)
}
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut nc = 0; let mut na = 0;
    for e in &ta {
        if e.dxf_class == "TCH_COLUMN" && nc < 5 {
            nc += 1;
            let pos = extract_position_v9(&e.raw_data);
            let poly = extract_column_poly_v8(&e.raw_data, e.handle_bits);
            println!("COLUMN {:X}: 柱心={:?} 截面={:?}", e.handle, pos.map(|(x,y,_)|(x,y)), poly.map(|p| size(&p)));
        }
        if e.dxf_class == "TCH_APRON" && na < 5 {
            na += 1;
            let pos = extract_position_v9(&e.raw_data);
            let poly = extract_floor_poly_v8(&e.raw_data, e.handle_bits);
            println!("APRON {:X}: 基点={:?} 顶点数={:?} 尺寸={:?}", e.handle, pos.map(|(x,y,z)|(x,y,z)), poly.as_ref().map(|p| p.len()), poly.map(|p| size(&p)));
        }
    }
}
