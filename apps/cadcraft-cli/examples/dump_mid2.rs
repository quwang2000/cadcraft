use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let handle = env::args().nth(2).unwrap_or("26BDB".into());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if !format!("{:X}", e.handle).contains(&handle) { continue; }
        // 到 byte标志(58) 之后 @166，然后试各种编码读，找字段版本20 + 位置点
        for mode in 0..3 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            let _ = br.read_object_type();
            let _ = br.read_byte();
            let _ = br.read_bit_double();
            let _ = br.read_bit_double();
            let v2 = br.read_byte();
            let flag = br.read_byte();
            println!("mode{}: 版本2={} byte标志={} @{}", mode, v2, flag, br.position_in_bits());
            // 从 @166 读软指针列表（试各种编码），直到 bit 位置接近 191（字段版本前）
            let mut vals = Vec::new();
            for _ in 0..6 {
                let bp = br.position_in_bits();
                let v = match mode {
                    0 => br.read_raw_char() as i64,      // 8bit
                    1 => br.read_bit_short() as i64,     // BS
                    _ => br.read_raw_ushort() as i64,    // 16bit
                };
                vals.push(format!("@{}={:x}", bp, v));
                if br.position_in_bits() >= 191 { break; }
            }
            println!("  软指针(mode{}): {}", mode, vals.join(" "));
            // 读字段版本
            let bp = br.position_in_bits();
            let fv = br.read_byte();
            println!("  字段版本 @{} = {}", bp, fv);
            // 读位置点
            let a = br.read_bit_double(); let bb = br.read_bit_double(); let c = br.read_bit_double();
            println!("  位置点重排(X,Y,Z)=({:.2},{:.2},{:.2})", c, a, bb);
        }
        break;
    }
}
