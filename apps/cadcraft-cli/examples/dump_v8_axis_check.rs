use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_axis_circles_v8, extract_position_v9, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_AXIS_LABEL" { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let circles = extract_axis_circles_v8(&e.raw_data, e.handle_bits);
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits);
        println!("AXIS {:X}: pos={:?}", e.handle, pos.map(|(x,y,z)|(x,y,z)));
        println!("  circles(N={}): {:?}", circles.len(), circles.iter().map(|c|(c.0,c.1)).collect::<Vec<_>>());
        if let Some(f) = &f {
            println!("  tail[2]={:?} tail[4..8]={:?}", f.tail_fields.get(2), &f.tail_fields[4..8.min(f.tail_fields.len())]);
            println!("  named={:?}", f.named_fields.iter().filter(|(n,_)|!n.starts_with("T20")&&!n.starts_with("TDBX")).map(|(n,v)|(n.clone(),v.clone())).collect::<Vec<_>>());
        }
    }
}
