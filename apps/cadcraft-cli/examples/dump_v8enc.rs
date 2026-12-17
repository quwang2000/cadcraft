use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, decrypt_field_v8};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 2 { break; }
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let units: Vec<u16> = t.chunks(2).filter_map(|c| if c.len()==2 { Some(u16::from_le_bytes([c[0],c[1]])) } else { None }).collect();
            let d = decrypt_field_v8(&units);
            println!("=== TCH_WALL {:X} text={}B 解密{}B ===", e.handle, t.len(), d.len());
            println!("  {:?}", String::from_utf8_lossy(&d));
        }
        n += 1;
    }
}
