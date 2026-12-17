use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if !e.dxf_class.contains("MTEXT") && e.dxf_class != "TCH_MTEXT" { continue; }
        if n >= 4 { break; }
        if let Some(mut r) = TianzhengReader::from_raw(&e.raw_data, e.handle_bits) {
            for t in r.read_tdb_text_full(&e.dxf_class) {
                let has_n = t.content.contains('\n');
                let has_r = t.content.contains('\r');
                println!("{} {:X} 含\n={} 含\r={} page_width={:.2} content={:?}", e.dxf_class, e.handle, has_n, has_r, t.page_width, t.content);
            }
        }
        n += 1;
    }
}
