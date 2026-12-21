use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_wall_centerlines_v8, expand_wall_double_lines};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut cls: Vec<(u64,(f64,f64,f64,f64,f64))> = Vec::new();
    for e in &ta {
        if e.dxf_class == "TCH_WALL" {
            for c in extract_wall_centerlines_v8(&e.raw_data, e.handle_bits) { cls.push((e.handle, c)); }
        }
    }
    println!("中心线 {} 段", cls.len());
    let all: Vec<(f64,f64,f64,f64,f64)> = cls.iter().map(|(_,c)| *c).collect();
    let segs = expand_wall_double_lines(&all);
    println!("双线 {} 段", segs.len());
    // 找共享端点（中心线端点重合），检查双线是否对齐
    let mut corners = 0;
    for i in 0..cls.len() {
        for j in (i+1)..cls.len() {
            let (_, a) = cls[i]; let (_, b) = cls[j];
            let d1 = ((a.0-b.0).powi(2)+(a.1-b.1).powi(2)).sqrt();
            let d2 = ((a.0-b.2).powi(2)+(a.1-b.3).powi(2)).sqrt();
            let d3 = ((a.2-b.0).powi(2)+(a.3-b.1).powi(2)).sqrt();
            let d4 = ((a.2-b.2).powi(2)+(a.3-b.3).powi(2)).sqrt();
            if d1 < 1.0 || d2 < 1.0 || d3 < 1.0 || d4 < 1.0 { corners += 1; }
        }
    }
    println!("共享端点(拐角) {} 对", corners);
}
