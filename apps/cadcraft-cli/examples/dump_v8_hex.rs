use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(3);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        println!("=== {} {:X} raw={}B handle_bits={} ===", class, e.handle, e.raw_data.len(), e.handle_bits);
        let lim = e.raw_data.len().min(64);
        for (i, chunk) in e.raw_data[..lim].chunks(16).enumerate() {
            let hexs: Vec<String> = chunk.iter().map(|x| format!("{:02x}", x)).collect();
            println!("  {:04x}: {}", i*16, hexs.join(" "));
        }
    }
}
