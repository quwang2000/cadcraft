use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn scan(raw: &[u8], label: &str) {
    let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
    let tc = br.read_object_type();
    let ver_ent = br.read_byte();
    let d08 = br.read_bit_double();
    let d10 = br.read_bit_double();
    let ver_text = br.read_byte();
    let flag = br.read_byte();
    let base = br.position_in_bits();
    println!("  {}: tc={} ver_ent={} ver_text={} flag={} base_bit={}", label, tc, ver_ent, ver_text, flag, base);
    // 扫描 base 之后 128 个 bit 位置，找 byte=20 后读 3 double，坐标合理（几百米内）才打印
    for off in 0..128 {
        br.set_position_in_bits(base + off);
        let v = br.read_byte();
        if v == 20 {
            let a = br.read_bit_double(); // Y
            let b = br.read_bit_double(); // Z
            let c = br.read_bit_double(); // X
            let (x, y, z) = (c, a, b);
            if x.is_finite() && y.is_finite() && z.is_finite() && (x != 0.0 || y != 0.0) && x.abs() < 1e7 && y.abs() < 1e7 {
                println!("    byte=20 @off={}: (x,y,z)=({:.1},{:.1},{:.1})", off, x, y, z);
            }
        }
    }
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_MTEXT" && (e.handle == 0x3AAC9 || e.handle == 0x47DE7 || e.handle == 0x49821)) {
        println!("=== {:X} ===", e.handle);
        scan(&e.raw_data, e.handle.to_string().as_str());
    }
}
