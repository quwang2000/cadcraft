use std::env; use std::fs; use std::io::Cursor; use std::path::PathBuf;
use acadrust::types::Handle;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(&bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let doc = &outcome.document;
    let hdr = &doc.header;
    println!("model_space_block_handle = {}", hdr.model_space_block_handle);
    println!("paper_space_block_handle = {}", hdr.paper_space_block_handle);
    println!("paper_space_insertion_base = {:?}", hdr.paper_space_insertion_base);
    println!("model_space_insertion_base = {:?}", hdr.model_space_insertion_base);
    println!("paper_space_ucs_origin = {:?}", hdr.paper_space_ucs_origin);

    // 位置(0,0) 实体的 handle（十六进制 → 十进制）
    let targets: [u64; 10] = [0x47DE7, 0x47DFF, 0x49821, 0x499A9, 0x7E5C2, 0xA213F, 0xB1452, 0x3AAC9, 0x3AAD5, 0x62978];
    for t in targets {
        match doc.get_entity(Handle::new(t)) {
            Some(e) => {
                let c = e.common();
                println!("  {:X} owner={} layer={} ({} 实体)", t, c.owner_handle, c.layer,
                    if c.owner_handle == hdr.model_space_block_handle { "模型空间" }
                    else if c.owner_handle == hdr.paper_space_block_handle { "布局空间" }
                    else { "其他块" });
            }
            None => println!("  {:X} (无实体)", t),
        }
    }
}
