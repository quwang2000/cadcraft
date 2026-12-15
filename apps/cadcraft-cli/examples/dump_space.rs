use std::env; use std::fs; use std::io::Cursor; use std::path::PathBuf;
use std::collections::HashMap;
use acadrust::types::Handle;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(&bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let doc = &outcome.document;
    let hdr = &doc.header;
    let ms = hdr.model_space_block_handle;
    let ps = hdr.paper_space_block_handle;
    // 遍历所有实体，统计 owner
    let mut owners: HashMap<u64, usize> = HashMap::new();
    let mut paper_entities: Vec<String> = Vec::new();
    for e in doc.entities() {
        let o = e.common().owner_handle.value();
        *owners.entry(o).or_default() += 1;
        if o == ps.value() {
            let name = format!("{:?}", e);
            paper_entities.push(name.chars().take(60).collect());
        }
    }
    println!("model_space={ms} paper_space={ps}");
    println!("owner 分布: {:?}", owners);
    println!("布局空间实体 {} 个:", paper_entities.len());
    for n in paper_entities.iter().take(15) { println!("  {n}"); }
}
