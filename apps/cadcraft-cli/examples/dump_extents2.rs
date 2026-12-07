use std::env; use std::fs; use std::path::PathBuf;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    let mut mn = (f64::MAX, f64::MAX);
    let mut mx = (f64::MIN, f64::MIN);
    let mut n = 0;
    for e in d.model.iter() {
        let bb = cadcraft_doc::entity_bounds(&d, e, 0);
        if bb.min.x.is_finite() && bb.max.x.is_finite() {
            mn.0 = mn.0.min(bb.min.x); mn.1 = mn.1.min(bb.min.y);
            mx.0 = mx.0.max(bb.max.x); mx.1 = mx.1.max(bb.max.y);
            n += 1;
        }
    }
    println!("{} 个实体 bounds: ({:.0},{:.0}) -> ({:.0},{:.0})", n, mn.0, mn.1, mx.0, mx.1);
}
