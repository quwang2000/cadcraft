//! dump TCH_ELEVATION 的 tail_fields（解密后）与 fixed_fields，看 flag/基线/引线/字高的实际值。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9, extract_position_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_ELEVATION") { continue; }
        if n >= 8 { break; }
        let pos = extract_position_v9(&e.raw_data);
        println!("=== h={:X} 顶点={:?} ===", e.handle, pos);
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  fixed_fields({}): {:?}", f.fixed_fields.len(), f.fixed_fields);
            println!("  tail_fields({}):", f.tail_fields.len());
            for (i, s) in f.tail_fields.iter().enumerate() {
                println!("    [{i}] {:?}", s);
            }
            println!("  named: {:?}", f.named_fields.iter().map(|(x,_)| x.as_str()).collect::<Vec<_>>());
        }
        n += 1;
    }
}
