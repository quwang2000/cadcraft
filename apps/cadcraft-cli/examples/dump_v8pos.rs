//! 精确扫描 wall 59E main 流 bit 80..1600，逐 bit 读 BD double，打印所有「坐标级」值
//! （|v|>50 且 finite），确定墙几何（起终点/高度/厚度）的确切 bit 位置与序列。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        println!("=== WALL {:X} ===", e.handle);
        for i in 80..1400 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(i);
            let v = br.read_bit_double();
            if v.is_finite() && v.abs() > 50.0 {
                println!("  BD double @bit{} = {:.4}", i, v);
            }
        }
        break;
    }
}
