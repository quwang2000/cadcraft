use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 明文 double 字节（17554.10 = 666666668624d140, 110890.36 = 295c8fc2a512fb40）
    let plain1: [u8;8] = 17554.10f64.to_le_bytes();
    let plain2: [u8;8] = 110890.36f64.to_le_bytes();
    println!("明文 17554.10 = {}", plain1.iter().map(|x|format!("{:02x}",x)).collect::<String>());
    println!("明文 110890.36 = {}", plain2.iter().map(|x|format!("{:02x}",x)).collect::<String>());
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        if e.raw_data.len() < 50 { continue; }
        // 位置点密文约在 type_code(10bit≈1.25B)+33 ≈ 字节34。读 28..50
        let hex: String = e.raw_data[28..50].iter().map(|x|format!("{:02x}",x)).collect();
        println!("{:X} {}B 字节28..50: {}", e.handle, e.raw_data.len(), hex);
        shown += 1;
        if shown >= 8 { break; }
    }
}
