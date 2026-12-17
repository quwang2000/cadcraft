use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        println!("=== TCH_WALL {:X} raw={}B handle_bits={} ===", e.handle, e.raw_data.len(), e.handle_bits);
        for (i, chunk) in e.raw_data.chunks(16).enumerate() {
            print!("  {:04x}: ", i*16);
            for byte in chunk { print!("{:02x} ", byte); }
            println!();
            if i >= 12 { break; }
        }
        n += 1;
    }
}
