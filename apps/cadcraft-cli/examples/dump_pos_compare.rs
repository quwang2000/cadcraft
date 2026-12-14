use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, TianzhengReader};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let pos_v9 = extract_position_v9(&e.raw_data);
        let full = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
            .as_mut()
            .and_then(|r| r.read_tdb_text(&e.dxf_class));
        let content = full.as_ref().map(|f| f.content.chars().take(16).collect::<String>()).unwrap_or_default();
        let pos = full.as_ref().map(|f| f.position).unwrap_or((0.0,0.0,0.0));
        println!("{} {:X} pos_v9={:?} rd_pos=({:.1},{:.1},{:.1}) txt={:?}",
            e.dxf_class, e.handle, pos_v9, pos.0, pos.1, pos.2, content);
        n += 1;
        if n >= 60 { break; }
    }
    eprintln!("total matched: {}", n);
}
