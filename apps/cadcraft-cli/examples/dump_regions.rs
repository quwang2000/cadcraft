use std::env; use std::fs; use std::path::PathBuf;
use std::io::Cursor;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let mut names: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for e in outcome.document.entities() {
        if let acadrust::entities::EntityType::Unknown(u) = &e {
            *names.entry(u.dxf_name.clone()).or_default() += 1;
        }
    }
    println!("=== 所有 Unknown 实体 dxf_name ===");
    for (n, c) in &names { println!("  {n}: {c}"); }
}
