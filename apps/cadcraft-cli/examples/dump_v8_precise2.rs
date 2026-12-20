use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let total = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_entity_data(&mut r, ot);
        // proxy fields
        let _cid = r.read_bit_long(); let _sub = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        // TEntityBase version
        let v = r.main_mut().read_byte();
        println!("WALL {:X} TEntityBase version={v} @{}", e.handle, r.position_in_bits());
        // version=10: fixed_double1/2 在 text 流(跳过)，软指针/字段容器在 main 流
        let flag = r.main_mut().read_byte();
        println!("  软指针 flag={flag} @{}", r.position_in_bits());
        if flag & 1 != 0 { let c = r.main_mut().read_byte(); for _ in 0..c { let _ = r.main_mut().read_handle(); } }
        if flag & 2 != 0 { let c = r.main_mut().read_byte(); for _ in 0..c { let _ = r.main_mut().read_handle(); } }
        println!("  软指针后 @{}", r.position_in_bits());
        // 字段容器
        let fc = r.main_mut().read_bit_long();
        println!("  字段容器 count={fc} @{}", r.position_in_bits());
        for _ in 0..fc { let ty = r.main_mut().read_raw_char() as i16; println!("    字段 type={ty} @{}", r.position_in_bits()); }
        break;
    }
}
