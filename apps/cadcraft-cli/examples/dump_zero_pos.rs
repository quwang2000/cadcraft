use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // dump 位置为 None 或 (0,0) 的 TCH_MTEXT/TCH_TEXT
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_MTEXT" || e.dxf_class == "TCH_TEXT") {
        let pos = extract_position_v9(&e.raw_data);
        let is_zero = pos.map(|(x,y,_)| x.abs() < 1.0 && y.abs() < 1.0).unwrap_or(true);
        if is_zero {
            let n = 64.min(e.raw_data.len());
            let h: Vec<String> = e.raw_data[..n].iter().map(|b| format!("{:02x}", b)).collect();
            println!("=== {} {:X} pos={:?} raw={}B ===", e.dxf_class, e.handle, pos, e.raw_data.len());
            println!("  {:04x}: {}", 0, h.join(" "));
        }
    }
}
