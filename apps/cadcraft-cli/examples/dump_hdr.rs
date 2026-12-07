use std::env; use std::fs; use std::path::PathBuf;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    for name in ["INSBASE", "EXTMIN", "EXTMAX", "SNAPBASE", "LIMMIN", "LIMMAX"] {
        println!("{name} = {:?}", d.header.point(name));
    }
}
