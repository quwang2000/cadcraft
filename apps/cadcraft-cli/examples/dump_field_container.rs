use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 找一个 extract_position_v9 能读出合理值的 TDbDimension2
    let e = ta.iter().find(|e| e.dxf_class == "TCH_DIMENSION2"
        && extract_position_v9(&e.raw_data).map_or(false, |(x,y,_)| x.abs()>5000.0 && y.abs()>5000.0)).unwrap();
    let pv9 = extract_position_v9(&e.raw_data);
    println!("handle={:X} pos_v9={:?}", e.handle, pv9);
    let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
    let tc = br.read_object_type();
    let ver_entity = br.read_byte();
    println!("type_code={} ver_entity={} @{}bit", tc, ver_entity, br.position_in_bits());
    let d08 = br.read_bit_double();
    let d10 = br.read_bit_double();
    println!("d08={:.2} d10={:.2} @{}bit", d08, d10, br.position_in_bits());
    // 软指针列表（version=3<16 → main 流 read_byte/read_handle）
    let flag = br.read_byte();
    println!("软指针 flag={:#x} @{}bit", flag, br.position_in_bits());
    if flag & 1 != 0 {
        let mut c = br.read_byte() as usize;
        if ver_entity > 6 { c += 0xfb; }
        for i in 0..c { let h = br.read_handle(); println!("  sp1[{}] handle={:#x} @{}bit", i, h, br.position_in_bits()); }
    }
    if flag & 2 != 0 {
        let mut c = br.read_byte() as usize;
        if ver_entity > 6 { c += 0xfd; }
        for i in 0..c { let h = br.read_handle(); println!("  sp2[{}] handle={:#x} @{}bit", i, h, br.position_in_bits()); }
    }
    println!("软指针后 @{}bit", br.position_in_bits());
    // 字段容器
    let count = br.read_bit_long();
    println!("字段容器 字段数={} @{}bit", count, br.position_in_bits());
    let mut total_val_bits = 0;
    for i in 0..count.min(60) {
        let ty = br.read_bit_short();
        let b0 = br.position_in_bits();
        match ty {
            0 => { br.read_bit(); }
            1 | 2 | 3 => { br.read_byte(); }
            4 | 5 => { br.read_bit_short(); }
            6 | 7 => { br.read_bit_long(); }
            100 => { let c2=br.read_bit_long(); for _ in 0..c2 { let _t=br.read_bit_short(); } }
            101 => {}
            200 => { br.read_bit_double(); }
            202 | 205 => { br.read_bit_double(); br.read_bit_double(); br.read_bit_double(); }
            201 | 203 | 204 | 206..=210 => { br.read_bit_double(); }
            _ => {}
        }
        total_val_bits += br.position_in_bits() - b0;
        if i < 15 { println!("  字段[{}] 类型={} 值{}bit", i, ty, br.position_in_bits()-b0); }
    }
    println!("字段容器后 @{}bit (值共{}bit)", br.position_in_bits(), total_val_bits);
    // 派生字段：版本byte×2 + 位置点
    let v1 = br.read_byte();
    let v2 = br.read_byte();
    let a = br.read_bit_double();
    let b = br.read_bit_double();
    let c = br.read_bit_double();
    println!("版本byte=({},{}) 位置点=({:.1},{:.1},{:.1}) @{}bit", v1, v2, c, a, b, br.position_in_bits());
}
