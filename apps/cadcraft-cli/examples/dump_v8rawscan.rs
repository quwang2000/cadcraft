//! 逐 bit 扫 main 流 raw double（64bit IEEE，无 BD 头），找墙几何值的精确 bit 位置。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let targets: [(f64, &str); 5] = [
        (-2081.50, "Y1"),
        (253064.00, "X1"),
        (2070.00, "height"),
        (250.00, "thick"),
        (-1404.55, "Y2"),
    ];
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        println!("=== WALL {:X} raw double 扫描 ===", e.handle);
        for i in 0..1200 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(i);
            let v = br.read_raw_double();
            if v.is_finite() {
                for (tv, name) in &targets {
                    if (v - tv).abs() < 0.01 {
                        println!("  raw_double @bit{} = {:.2} (~{})", i, v, name);
                    }
                }
            }
        }
        break;
    }
}
