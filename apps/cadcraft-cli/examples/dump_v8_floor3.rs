use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_APRON" || e.handle != 0x69D { continue; }
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        // 逐 bit 读 raw short，找 3~200 的顶点数
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        for i in 0..(total-16).min(1500) {
            br.set_position_in_bits(i);
            let v = br.read_raw_short() as i64;
            if v >= 3 && v <= 200 {
                // 也打印前一个 byte
                br.set_position_in_bits(i);
                let b0 = br.read_byte();
                let n = br.read_raw_short();
                println!("  @bit{i}: byte={b0} ushort={n}");
            }
        }
        break;
    }
}
