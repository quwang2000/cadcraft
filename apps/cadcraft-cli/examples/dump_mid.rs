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
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let _ = br.read_byte();      // 版本3
        let _ = br.read_bit_double(); // +0x08
        let _ = br.read_bit_double(); // +0x10
        let v2 = br.read_byte();      // TDbText版本
        let v3 = br.read_byte();      // 字段版本?
        println!("版本2={} 版本3={} @{}", v2, v3, br.position_in_bits());
        // 从 @166 读 softpointer 列表（试 read_bit_long ×N）
        for i in 0..6 {
            let bp = br.position_in_bits();
            let h = br.read_bit_long();
            println!("  软指针[{}] @{} = {} (0x{:x})", i, bp, h, h as u32);
            if br.position_in_bits() >= 199 { break; }
        }
        println!("@{}", br.position_in_bits());
        // 从当前读位置点
        let a = br.read_bit_double();
        let b = br.read_bit_double();
        let c = br.read_bit_double();
        println!("位置点重排(X,Y,Z)=({:.2},{:.2},{:.2})", c, a, b);
        break;
    }
}
