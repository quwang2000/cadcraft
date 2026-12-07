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
        let _ = br.read_byte();
        let _ = br.read_bit_double();
        let _ = br.read_bit_double();
        let v2 = br.read_byte();
        let flag = br.read_byte();
        println!("版本2={} byte标志={:02x} @{}", v2, flag, br.position_in_bits());
        // 从 @166 读软指针列表：byte标志 bit1=1 → 列表2。读 byte 计数 + handle
        let cnt = br.read_byte();
        println!("byte计数={} @{}", cnt, br.position_in_bits());
        for i in 0..cnt.min(5) {
            let bp = br.position_in_bits();
            let h = br.read_bit_long();
            println!("  handle[{}] @{} = {} (0x{:x})", i, bp, h, h as u32);
        }
        println!("软指针列表后 @{}（应191）", br.position_in_bits());
        let fv = br.read_byte();
        println!("字段版本={} @{}", fv, br.position_in_bits());
        let a = br.read_bit_double(); let bb = br.read_bit_double(); let c = br.read_bit_double();
        println!("位置点重排(X,Y,Z)=({:.2},{:.2},{:.2})", c, a, bb);
        break;
    }
}
