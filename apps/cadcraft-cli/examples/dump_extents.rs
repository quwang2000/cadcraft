use std::env; use std::fs; use std::path::PathBuf;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    let bb = cadcraft_doc::bounds_of(&d, &d.model);
    println!("extents: ({:.0},{:.0}) -> ({:.0},{:.0})", bb.min.x, bb.min.y, bb.max.x, bb.max.y);
}
