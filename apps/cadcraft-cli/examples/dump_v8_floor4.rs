use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let bd = |raw: &[u8], bit: i64| -> (f64, i64) {
        let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        r.set_position_in_bits(bit);
        let v = r.read_bit_double();
        (v, r.position_in_bits() - bit)
    };
    let rd = |raw: &[u8], bit: i64| -> f64 {
        let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        r.set_position_in_bits(bit);
        r.read_raw_double()
    };
    for e in &ta {
        if e.dxf_class != "TCH_APRON" || e.handle != 0x69D { continue; }
        // 从 @291 起读 readByte + readInt16 顶点数，然后连续读顶点，对比 3×BD vs 2×BD+raw
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(291);
        let ver = br.read_byte();
        let n = br.read_raw_short();
        println!("@291: byte={ver} ushort={n}");
        // 从 @315 起，连续读 6 个顶点，用 2×BD+raw 和 3×BD 两种
        let mut p = 315i64;
        println!("--- 3×BD 读法 ---");
        for k in 0..6 {
            let (x,l1) = bd(&e.raw_data, p);
            let (y,l2) = bd(&e.raw_data, p+l1);
            let (z,l3) = bd(&e.raw_data, p+l1+l2);
            println!("  顶点{k}: ({x:.2},{y:.2},{z:.2}) @{p}");
            p += l1+l2+l3;
        }
        let mut p = 315i64;
        println!("--- 2×BD+raw 读法 ---");
        for k in 0..6 {
            let (x,l1) = bd(&e.raw_data, p);
            let (y,l2) = bd(&e.raw_data, p+l1);
            let z = rd(&e.raw_data, p+l1+l2);
            println!("  顶点{k}: ({x:.2},{y:.2},{z:.2}) @{p}");
            p += l1+l2+64;
        }
        break;
    }
}
