use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_WALL".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        let total = (e.raw_data.len() as i64) * 8;
        // 精确读前导：common data + 直接 TEntityBase（天正不是 proxy entity，无 class_id/subclass）
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_entity_data(&mut r, ot);
        println!("{} {:X}: common 结束 @{}", class, e.handle, r.position_in_bits());
        // TEntityBase::DwgInFields（version=10）
        let v = r.main_mut().read_byte();
        let fv = r.main_mut().read_byte();  // v>8 时读 field_version
        println!("  version={v} field_version={fv} @{}", r.position_in_bits());
        // v>=10: readString Layout2Wcs（BS char_count + UTF-16）
        let l2w = r.read_variable_text();
        println!("  Layout2Wcs={:?} @{}", l2w, r.position_in_bits());
        // fixed_double1/2：TDReadDouble，field_version=0<16 → filer readDouble（vtable 0x188）
        // 测试 BD vs raw double
        let p = r.position_in_bits();
        let d1_bd = r.main_mut().read_bit_double();
        let d2_bd = r.main_mut().read_bit_double();
        println!("  [BD] fixed_double1={d1_bd} fixed_double2={d2_bd} @{}", r.position_in_bits());
        // 软指针 flag
        let flag = r.main_mut().read_byte();
        println!("  软指针 flag=0x{flag:02x} @{}", r.position_in_bits());
        if flag & 1 != 0 { let cnt = r.main_mut().read_byte() as usize; println!("    list1 count={cnt}"); for _ in 0..cnt { let _ = r.main_mut().read_handle(); } }
        if flag & 2 != 0 { let cnt = r.main_mut().read_byte() as usize; println!("    list2 count={cnt}"); for _ in 0..cnt { let _ = r.main_mut().read_handle(); } }
        // 字段容器（v>4）
        let fc = r.main_mut().read_bit_long();
        println!("  字段容器 count={fc} @{}", r.position_in_bits());
        // 起点/终点（BD×3 流序 Y,Z,X）
        let y1 = r.main_mut().read_bit_double(); let z1 = r.main_mut().read_bit_double(); let x1 = r.main_mut().read_bit_double();
        let y2 = r.main_mut().read_bit_double(); let z2 = r.main_mut().read_bit_double(); let x2 = r.main_mut().read_bit_double();
        println!("  起点=({x1:.2},{y1:.2},{z1:.2}) 终点=({x2:.2},{y2:.2},{z2:.2})");
    }
}
