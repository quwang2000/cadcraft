use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};

// 验证 from_raw 改后(bit149 读 version)文字内容/位置仍读对。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" { continue; }
        if n >= 4 { break; }
        n += 1;
        match TianzhengReader::from_raw(&e.raw_data, e.handle_bits) {
            Some(mut r) => {
                let texts = r.read_tdb_text_full(&e.dxf_class);
                for t in texts {
                    println!("{} {:X}: version={} fv={} content={:?} pos=({:.1},{:.1}) h={:.2}",
                        e.dxf_class, e.handle, r.version, r.field_version, t.content, t.position.0, t.position.1, t.height);
                }
            }
            None => println!("{} {:X}: from_raw None", e.dxf_class, e.handle),
        }
    }
}
