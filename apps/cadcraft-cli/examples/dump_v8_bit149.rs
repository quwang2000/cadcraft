use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

// 验证：readUInt8 从 raw_data 绝对 bit(bi*8+bitoff)=bit149 读 version。
// Frida 实测墙/文字 bi=18 bitoff=5 → bit149=version=13, bit157=field_version=20。
// 对所有实体类别各取 1 个，看 bit149 是否都读对。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut seen: Vec<String> = Vec::new();
    for e in &ta {
        if seen.contains(&e.dxf_class) { continue; }
        seen.push(e.dxf_class.clone());
        let mut r = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        r.set_position_in_bits(149);
        let v = r.read_byte();
        let fv = r.read_byte();
        println!("{:<18} {:X}: bit149 version={} field_version={}  raw={}B handle_bits={}",
            e.dxf_class, e.handle, v, fv, e.raw_data.len(), e.handle_bits);
    }
}
