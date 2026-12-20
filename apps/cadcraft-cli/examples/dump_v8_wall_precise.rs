use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader, extract_wall_segments_v8};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 3 { break; }
        let segs_scan = extract_wall_segments_v8(&e.raw_data, e.handle_bits);
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits).unwrap();
        let ver = r.version;
        let eb = r.read_entity_base();
        let p1 = r.read_td_point3d();
        let p2 = r.read_td_point3d();
        println!("WALL {:X}: version={} 扫描起点={:?} 精确读 p1={:?} p2={:?}",
            e.handle, ver,
            segs_scan.first().map(|s| (s.0, s.1, s.2)),
            p1, p2);
        n += 1;
    }
}
