use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, extract_wall_centerlines_v8};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 收集墙端点（中心线起点/终点）
    let mut wall_pts: Vec<(f64,f64)> = Vec::new();
    for e in &ta {
        if e.dxf_class == "TCH_WALL" {
            for (x1,y1,x2,y2,_) in extract_wall_centerlines_v8(&e.raw_data, e.handle_bits) {
                wall_pts.push((x1,y1)); wall_pts.push((x2,y2));
            }
        }
    }
    // 柱子柱心，找最近的墙端点（拐角）
    let mut nc = 0;
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" { continue; }
        if nc >= 8 { break; }
        nc += 1;
        let pos = extract_position_v9(&e.raw_data);
        if let Some((cx,cy,_)) = pos {
            let mut best = f64::INFINITY;
            for &(wx,wy) in &wall_pts {
                let d = ((cx-wx).powi(2) + (cy-wy).powi(2)).sqrt();
                if d < best { best = d; }
            }
            println!("COLUMN {:X}: 柱心=({cx:.0},{cy:.0}) 最近墙节点距离={best:.0}mm", e.handle);
        }
    }
}
