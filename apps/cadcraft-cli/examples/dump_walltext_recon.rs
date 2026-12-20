use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 2 { break; }
        println!("===== TCH_WALL {:X} raw={}B =====", e.handle, e.raw_data.len());
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            println!("  text流 {}B hex: {}", t.len(), t.iter().take(80).map(|x| format!("{:02x}", x)).collect::<Vec<_>>().join(" "));
            let mut units: Vec<u16> = Vec::new();
            for c in t.chunks(2) { if c.len()==2 { units.push(u16::from_le_bytes([c[0],c[1]])); } }
            println!("  前20 code unit: {}", units.iter().take(20).map(|u| format!("{:04X}", u)).collect::<Vec<_>>().join(" "));
            let strings = parse_text_strings(&t);
            println!("  {} 个字符串:", strings.len());
            for (i,s) in strings.iter().enumerate() {
                let us: Vec<u16> = s.encode_utf16().collect();
                let uh: Vec<String> = us.iter().take(8).map(|u| format!("{:04X}",u)).collect();
                println!("    [{}] n={} {} {:?}", i, us.len(), uh.join(" "), s);
            }
        }
        n += 1;
    }
}
