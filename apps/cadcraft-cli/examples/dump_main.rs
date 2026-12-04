use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let cls = env::args().nth(2).unwrap_or_default();
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
    use acadrust::io::dwg::DwgVersion;
    use acadrust::types::DxfVersion;
    let mut shown = 0;
    for e in &ta {
        if !cls.is_empty() && e.dxf_class != cls { continue; }
        if shown >= 2 { break; }
        shown += 1;
        println!("===== {} {:X} =====", e.dxf_class, e.handle);
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let count = br.read_bit_long();
        println!("  字段数(BL) = {} @{}", count, br.position_in_bits());
        for i in 0..count.min(30) {
            let before = br.position_in_bits();
            let ty = br.read_raw_char();
            match ty {
                0 => println!("    [{}] @{} bool={}", i, before, br.read_bit()),
                1|2 => println!("    [{}] @{} char={}", i, before, br.read_raw_char()),
                3 => println!("    [{}] @{} byte={}", i, before, br.read_raw_char()),
                4 => println!("    [{}] @{} u16={}", i, before, br.read_bit_short()),
                5 => println!("    [{}] @{} i16={}", i, before, br.read_bit_short()),
                6 => println!("    [{}] @{} i32={}", i, before, br.read_bit_long()),
                200..=210 => println!("    [{}] @{} double={:.4}", i, before, br.read_bit_double()),
                _ => println!("    [{}] @{} 类型{} (default)", i, before, ty),
            }
        }
        println!("  字段容器后 @{}", br.position_in_bits());
        for i in 0..6 {
            let before = br.position_in_bits();
            let v = br.read_bit_double();
            println!("  子对象double[{}] @{} = {:.4}", i, before, v);
        }
    }
}
