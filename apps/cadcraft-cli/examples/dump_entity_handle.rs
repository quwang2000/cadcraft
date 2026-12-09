use std::env; use std::fs; use std::io::Cursor; use std::path::PathBuf;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(&bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let doc = &outcome.document;
    let targets = [103u64, 5, 406, 306, 603, 196, 67, 324, 132, 8, 261];
    println!("=== 目标 handle 对应实体 ===");
    for t in targets {
        match doc.get_entity(acadrust::types::Handle::new(t)) {
            Some(e) => println!("  {} -> entity {:?}", t, e),
            None => println!("  {} -> (无实体)", t),
        }
    }
    // 实体 handle 范围
    let mut hs: Vec<u64> = Vec::new();
    for e in doc.entities() {
        // entities() 不含 handle，这里只统计类型
        let _ = e;
    }
}
