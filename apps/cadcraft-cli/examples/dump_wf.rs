use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{extract_text_entities, read_tianzheng};
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut wf = std::collections::BTreeMap::new();
    for e in &ta {
        for t in extract_text_entities(&e.graphic_data) {
            let k = (t.width_factor * 100.0).round() as i32;
            *wf.entry(k).or_insert(0usize) += 1;
        }
    }
    for (k, v) in &wf { println!("  width_factor≈{:.2}: {v}", *k as f64 / 100.0); }
}
