use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let ver = br.read_byte();
        println!("=== TCH_WALL {:X} 版本byte={} ===", e.handle, ver);
        // 连续读 main 流前 N 个 BD double，找坐标（几十~几百米 mm）
        for i in 0..12 {
            let pos = br.position_in_bits();
            let v = br.read_bit_double();
            if v.is_finite() {
                println!("  double[{}] @{}bit = {:.2}", i, pos, v);
            }
        }
        n += 1;
    }
}
