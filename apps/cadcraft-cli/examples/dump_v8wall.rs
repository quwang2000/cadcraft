use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        println!("=== TCH_WALL {:X} raw={}B handle_bits={} ===", e.handle, e.raw_data.len(), e.handle_bits);
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            println!("  text流(原始)={:?}", &t[..t.len().min(300)]);
            let ps = parse_text_strings(&t);
            println!("  parse_text_strings ({}个):", ps.len());
            for (i, s) in ps.iter().enumerate() {
                println!("    [{}] = {:?}", i, s);
            }
        }
        n += 1;
    }
}
