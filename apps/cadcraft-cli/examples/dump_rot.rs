use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{extract_text_entities, read_tianzheng};
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut nz = std::collections::BTreeMap::new();
    for e in &ta {
        for t in extract_text_entities(&e.graphic_data) {
            let deg = t.rotation.to_degrees();
            let k = (deg / 10.0).round() as i32 * 10;
            *nz.entry(k).or_insert(0usize) += 1;
        }
    }
    for (k, v) in &nz { println!("  rot≈{:>3}°: {v}", k); }
}
