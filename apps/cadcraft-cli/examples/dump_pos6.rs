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
        let tc = br.read_object_type();
        println!("type_code={} @{}", tc, br.position_in_bits());
        let v1 = br.read_byte();
        println!("版本1={} @{}", v1, br.position_in_bits());
        let d08 = br.read_bit_double();
        println!("+0x08={:.6} @{}", d08, br.position_in_bits());
        let d10 = br.read_bit_double();
        println!("+0x10={:.6} @{}", d10, br.position_in_bits());
        let v2 = br.read_byte();
        let v3 = br.read_byte();
        println!("版本2={} 版本3={} @{}", v2, v3, br.position_in_bits());
        // 从当前 bit 读位置点（read_bit_double ×3 + 重排）
        let a = br.read_bit_double();
        let b = br.read_bit_double();
        let c = br.read_bit_double();
        println!("位置点@{} = ({:.2},{:.2},{:.2}) 重排后(X,Y,Z)=({:.2},{:.2},{:.2})", br.position_in_bits(), a, b, c, c, a, b);
        println!("目标: (40645.7,-7379.8,0) 即序列化(Y,Z,X)=(-7379.8,0,40645.7)");
        break;
    }
}
