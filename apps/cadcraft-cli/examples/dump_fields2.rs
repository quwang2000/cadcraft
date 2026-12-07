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
        println!("===== {} {:X} =====", e.dxf_class, e.handle);
        // 试 RS(16bit raw) 读类型
        for mode in 0..2 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            let tc = br.read_object_type();
            let ver = br.read_byte();
            let count = br.read_bit_long();
            println!("mode{}: type_code={} ver={} 字段数={} @{}", mode, tc, ver, count, br.position_in_bits());
            let mut n = 0;
            for i in 0..count.min(40) {
                let bp = br.position_in_bits();
                let ty = if mode == 0 { br.read_raw_short() as i32 } else { br.read_bit_short() as i32 };
                match ty {
                    0 => { br.read_bit(); }
                    1 | 2 => { br.read_raw_char(); }
                    3 => { br.read_raw_char(); }
                    4 => { br.read_bit_short(); }
                    5 => { br.read_bit_short(); }
                    6 => { br.read_bit_long(); }
                    7 => { br.read_bit_long(); }
                    200..=210 => { br.read_bit_double(); }
                    _ => {}
                }
                if i < 5 { println!("  [{}] @{} 类型{} -> @{}", i, bp, ty, br.position_in_bits()); }
                n = i;
            }
            println!("mode{}: 字段容器后 @{}（位置点应在199）", mode, br.position_in_bits());
        }
        break;
    }
}
