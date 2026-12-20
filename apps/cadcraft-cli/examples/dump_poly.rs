use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_doc::EntityKind;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    let mut n = 0;
    for e in d.model.iter() {
        if let EntityKind::Tianzheng(t) = &e.kind {
            if t.class_name == "TCH_COLUMN" && n < 2 {
                println!("COLUMN {:?}:", e.handle);
                for poly in &t.polys { println!("  poly {}顶点: {:?}", poly.len(), poly); }
                n += 1;
            }
        }
    }
}
