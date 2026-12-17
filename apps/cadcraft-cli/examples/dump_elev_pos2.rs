use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, TianzhengReader};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let mut n=0;
    for e in read_tianzheng(&b).unwrap() {
        if e.dxf_class != "TCH_ELEVATION" { continue; }
        if n >= 5 { break; }
        let pos = extract_position_v9(&e.raw_data);
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits);
        let elev = r.as_mut().and_then(|r| r.read_tdb_symb_elevation());
        println!("{:X} pos_v9={:?}", e.handle, pos);
        if let Some(ev) = &elev {
            println!("  elev: vertex=({:.1},{:.1}) height={:.2} base_len={:.2} leader_len={:.2} flag={}", ev.vertex.0, ev.vertex.1, ev.height, ev.base_len, ev.leader_len, ev.flag);
        }
        if let Some(rr) = r.as_mut() {
            for t in rr.read_tdb_text_full("TCH_ELEVATION") {
                println!("  text: pos=({:.1},{:.1}) content={:?}", t.position.0, t.position.1, t.content);
            }
        }
        n += 1;
    }
}
