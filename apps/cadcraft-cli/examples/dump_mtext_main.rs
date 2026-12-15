use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_MTEXT") {
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let _ver_entity = br.read_byte();
        let _d08 = br.read_bit_double();
        let _d10 = br.read_bit_double();
        let _ver_text = br.read_byte();
        let _flag = br.read_byte();
        // 扫描字段版本=20，读位置点(3BD) + 字高(BD) + 旋转(BD)
        let base = br.position_in_bits();
        for off in 0..160 {
            br.set_position_in_bits(base + off);
            let v = br.read_byte();
            if v != 20 { continue; }
            let a = br.read_bit_double(); // Y
            let b = br.read_bit_double(); // Z
            let c = br.read_bit_double(); // X
            let height = br.read_bit_double();
            let rot = br.read_bit_double();
            if (c != 0.0 || a != 0.0) && c.abs() < 1e7 && a.abs() < 1e7
                && height > 0.1 && height < 1000.0 {
                println!("{:X} 位置=({:.1},{:.1},{:.1}) 字高={:.4} 旋转={:.4}", e.handle, c, a, b, height, rot);
                break;
            }
        }
    }
}
