use std::env; use std::fs; use std::path::PathBuf;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    for e in d.model.iter() {
        if let cadcraft_doc::EntityKind::Insert(ins) = &e.kind {
            let bb = cadcraft_doc::entity_bounds(&d, e, 0);
            println!("Insert {:?} 插入点=({:.0},{:.0}) bounds=({:.0},{:.0})-({:.0},{:.0})",
                ins.block, ins.insert.x, ins.insert.y, bb.min.x, bb.min.y, bb.max.x, bb.max.y);
        }
    }
}
