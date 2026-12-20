use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 统计各实体类别的坐标范围（extract_position_v9 或 wall segments）
    use std::collections::HashMap;
    let mut minx = f64::MAX; let mut maxx = f64::MIN; let mut miny = f64::MAX; let mut maxy = f64::MIN;
    let mut wall_minx = f64::MAX; let mut wall_maxx = f64::MIN;
    let mut text_minx = f64::MAX; let mut text_maxx = f64::MIN;
    let mut class_count: HashMap<String, usize> = HashMap::new();
    for e in &ta {
        *class_count.entry(e.dxf_class.clone()).or_insert(0) += 1;
        let is_wall = e.dxf_class == "TCH_WALL";
        let is_text = e.dxf_class == "TCH_TEXT" || e.dxf_class == "TCH_MTEXT";
        if is_wall {
            let segs = craft_dwg::tianzheng::extract_wall_segments_v8(&e.raw_data, e.handle_bits);
            for (x1,y1,_,x2,y2,_) in segs {
                wall_minx = wall_minx.min(x1).min(x2);
                wall_maxx = wall_maxx.max(x1).max(x2);
                minx = minx.min(x1).min(x2); maxx = maxx.max(x1).max(x2);
                miny = miny.min(y1).min(y2); maxy = maxy.max(y1).max(y2);
            }
        } else if is_text {
            if let Some((x,y,_)) = extract_position_v9(&e.raw_data) {
                text_minx = text_minx.min(x); text_maxx = text_maxx.max(x);
                minx = minx.min(x); maxx = maxx.max(x);
                miny = miny.min(y); maxy = maxy.max(y);
            }
        } else {
            if let Some((x,y,_)) = extract_position_v9(&e.raw_data) {
                minx = minx.min(x); maxx = maxx.max(x);
                miny = miny.min(y); maxy = maxy.max(y);
            }
        }
    }
    println!("实体类别统计:");
    let mut v: Vec<_> = class_count.iter().collect();
    v.sort_by(|a,b| b.1.cmp(a.1));
    for (k,c) in v { println!("  {k}: {c}"); }
    println!("\n墙 X 范围: [{wall_minx:.0}, {wall_maxx:.0}]");
    println!("文字 X 范围: [{text_minx:.0}, {text_maxx:.0}]");
    println!("全实体 X 范围: [{minx:.0}, {maxx:.0}]  Y 范围: [{miny:.0}, {maxy:.0}]");
}
