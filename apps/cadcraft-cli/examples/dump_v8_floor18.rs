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
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("APRON 69D，扫描 (Y, Z=-450, X) 序 BD 三元组:");
        let coord = |v: f64| v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7;
        let elev = |v: f64| v.is_finite() && (v + 450.0).abs() < 10.0;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0i64;
        let mut hits = 0;
        while i < total - 200 && hits < 15 {
            br.set_position_in_bits(i);
            let y = br.read_bit_double();
            let l1 = br.position_in_bits() - i;
            let z = br.read_bit_double();
            let l2 = br.position_in_bits() - i - l1;
            let x = br.read_bit_double();
            if coord(y) && elev(z) && coord(x) {
                println!("  顶点: X={x:.2} Y={y:.2} Z={z:.2} @bit{i}");
                hits += 1;
                i += l1 + l2 + 64;
            } else { i += 1; }
        }
        break;
    }
}
