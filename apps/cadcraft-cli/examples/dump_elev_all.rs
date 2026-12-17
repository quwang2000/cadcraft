use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut cnt=0; let mut flagcnt=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_ELEVATION" { continue; }
        cnt += 1;
        if let Some(mut r) = TianzhengReader::from_raw(&e.raw_data, e.handle_bits) {
            for t in r.read_tdb_text_full("TCH_ELEVATION") {
                if t.content.contains("标高") { flagcnt += 1; println!("{:X} content={:?}", e.handle, t.content); }
            }
        }
    }
    println!("总标高={}，content含'标高'={}", cnt, flagcnt);
}
