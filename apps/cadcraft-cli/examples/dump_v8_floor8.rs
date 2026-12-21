use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_APRON" || e.handle != 0x69D { continue; }
        // 从 @315 连续读 BD double（20 个），看散水矩形顶点序列
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut p = 315i64;
        println!("从 @315 连续读 BD double:");
        for k in 0..20 {
            br.set_position_in_bits(p);
            let v = br.read_bit_double();
            let l = br.position_in_bits() - p;
            println!("  [{k}] @{p}: {v:.2} (消耗{l}bit)");
            p += l;
        }
        // 从 @909 也读
        let mut p = 909i64;
        println!("从 @909 连续读 BD double:");
        for k in 0..12 {
            br.set_position_in_bits(p);
            let v = br.read_bit_double();
            let l = br.position_in_bits() - p;
            println!("  [{k}] @{p}: {v:.2} (消耗{l}bit)");
            p += l;
        }
        break;
    }
}
