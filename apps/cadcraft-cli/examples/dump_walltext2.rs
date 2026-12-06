use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, extract_wall_segments};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 墙几何（proxy graphics type 6）
    let mut walls = Vec::new();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let segs = extract_wall_segments(&e.graphic_data);
        if segs.is_empty() { continue; }
        let (mut minx, mut miny, mut maxx, mut maxy) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for (x1,y1,_,x2,y2,_) in &segs { minx=minx.min(*x1).min(*x2); miny=miny.min(*y1).min(*y2); maxx=maxx.max(*x1).max(*x2); maxy=maxy.max(*y1).max(*y2); }
        walls.push((e.handle, segs.len(), minx, miny, maxx, maxy));
    }
    println!("=== 墙几何（proxy graphics type6）===");
    for (h, n, minx, miny, maxx, maxy) in walls.iter().take(10) {
        println!("  墙 {:X}: {}段 X[{:.0},{:.0}] Y[{:.0},{:.0}] mm", h, n, minx, maxx, miny, maxy);
    }
    // 文字坐标（V9：X=fixed[0], Y=tail大数÷2^39）
    println!("\n=== V9 文字坐标（X=fixed[0], Y=tail÷2^39）===");
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        let x = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let ys: Vec<f64> = f.tail_fields.iter().filter_map(|s| s.parse::<f64>().ok()).filter(|v| v.abs()>1e14).map(|v| v/549755813888.0).collect();
        let y = ys.first().copied().unwrap_or(0.0);
        println!("  {} {:X}: X={:8.1} Y={:8.1} 大数Y={:?}", e.dxf_class, e.handle, x, y, ys);
        shown += 1; if shown >= 20 { break; }
    }
}
