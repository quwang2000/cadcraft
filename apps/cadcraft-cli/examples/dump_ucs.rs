use std::env; use std::fs; use std::path::PathBuf;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    let frame = cadcraft_engine::ucs::current_frame(&d, &cadcraft_doc::Space::Model);
    println!("UCS origin=({:.0},{:.0},{:.0}) x=({:.2},{:.2},{:.2}) y=({:.2},{:.2},{:.2})",
        frame.origin.x, frame.origin.y, frame.origin.z,
        frame.x.x, frame.x.y, frame.x.z, frame.y.x, frame.y.y, frame.y.z);
    println!("UCSNAME={:?}", d.header.str("UCSNAME", ""));
}
