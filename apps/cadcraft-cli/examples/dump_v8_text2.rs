use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        if c >= 12 { break; }
        c += 1;
        let pos = extract_position_v9(&e.raw_data);
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits);
        let content = f.as_ref().and_then(|f| {
            f.named_fields.iter().rev().find_map(|(n,v)| {
                if n.is_empty() || n.starts_with("T20") || n.contains("标高") { return None; }
                if e.dxf_class.starts_with("cn:TDb") { if !v.is_empty() { Some(v.clone()) } else { None } }
                else { Some(n.clone()) }
            })
        });
        println!("{} {:X} pos={:?} content={:?}", e.dxf_class, e.handle, pos, content);
    }
}
