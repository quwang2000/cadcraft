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
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut p = 317i64;
        println!("从 @317 连续读 raw double (64bit):");
        for k in 0..20 {
            br.set_position_in_bits(p);
            let v = br.read_raw_double();
            println!("  [{k}] @{p}: {v:.2}");
            p += 64;
        }
        break;
    }
}
