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
        // 从 @166 逐 bit 读 read_byte，找值 20（字段版本）
        for off in 166..=210 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(off);
            let v = br.read_byte();
            if v == 20 {
                // 验证：读字段版本20后，读位置点应命中
                let a = br.read_bit_double(); let bb = br.read_bit_double(); let c = br.read_bit_double();
                println!("off={} 字段版本=20 位置点重排(X,Y,Z)=({:.2},{:.2},{:.2})", off, c, a, bb);
            }
        }
        break;
    }
}
