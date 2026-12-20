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
        let _ = r.read_bit_long(); let _ = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        let v = r.main_mut().read_byte();
        let fv = r.main_mut().read_byte();
        println!("WALL {:X}: version={v} 字段版本={fv} @{}", e.handle, r.position_in_bits());
        // version ≥ 10: Layout2Wcs 字符串（readString 0xc0，main 流）
        let l2w = r.read_variable_text();
        println!("  Layout2Wcs={l2w:?} @{}", r.position_in_bits());
        let d1 = r.main_mut().read_bit_double();
        let d2 = r.main_mut().read_bit_double();
        println!("  fixed_double1={d1} fixed_double2={d2} @{}", r.position_in_bits());
        let flag = r.main_mut().read_byte();
        println!("  软指针flag={flag} @{}", r.position_in_bits());
        if flag & 1 != 0 { let c = r.main_mut().read_byte(); for _ in 0..c { let _ = r.main_mut().read_handle(); } }
        if flag & 2 != 0 { let c = r.main_mut().read_byte(); for _ in 0..c { let _ = r.main_mut().read_handle(); } }
        let fc = r.main_mut().read_bit_long();
        println!("  字段容器 count={fc} @{}", r.position_in_bits());
        let y = r.main_mut().read_bit_double(); let z = r.main_mut().read_bit_double(); let x = r.main_mut().read_bit_double();
        println!("  起点=({x:.1},{y:.1},{z:.1})");
        let y2 = r.main_mut().read_bit_double(); let z2 = r.main_mut().read_bit_double(); let x2 = r.main_mut().read_bit_double();
        println!("  终点=({x2:.1},{y2:.1},{z2:.1})");
        break;
    }
}
