use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_doc::EntityKind;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    let mut col = 0; let mut axis = 0;
    for e in d.model.iter() {
        if let EntityKind::Tianzheng(t) = &e.kind {
            if t.class_name == "TCH_COLUMN" && col < 3 {
                println!("COLUMN {:?}: segs={} circles={} polys={} texts={}", e.handle, t.segments.len(), t.circles.len(), t.polys.len(), t.texts.len());
                for c in t.circles.iter().take(2) { println!("   circle: ({:.1},{:.1}) r={:.1}", c.0, c.1, c.3); }
                for p in t.polys.iter().take(1) { println!("   poly: {} 顶点", p.len()); }
                col += 1;
            }
            if t.class_name == "TCH_AXIS_LABEL" && axis < 3 {
                println!("AXIS {:?}: segs={} circles={} polys={} texts={}", e.handle, t.segments.len(), t.circles.len(), t.polys.len(), t.texts.len());
                for c in t.circles.iter().take(2) { println!("   circle: ({:.1},{:.1}) r={:.1}", c.0, c.1, c.3); }
                for x in t.texts.iter().take(3) { println!("   text: {:?} @({:.1},{:.1})", x.text, x.x, x.y); }
                axis += 1;
            }
        }
    }
}
