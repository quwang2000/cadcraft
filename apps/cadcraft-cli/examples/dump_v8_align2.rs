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
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_entity_data(&mut r, ot);
        let _ = r.read_bit_long(); let _ = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        let v = r.main_mut().read_byte();
        let fv = if v > 8 { r.main_mut().read_byte() } else { 0 };
        println!("{} {:X} version={v} field_version={fv} @{}", class, e.handle, r.position_in_bits());
        // Layout2Wcs: readString = readInt16(raw short 16bit) + seekFloor + UTF-16
        let cc = r.main_mut().read_raw_short();
        if cc > 0 { let _ = r.main_mut().read_bytes(cc as usize * 2); }
        // seekFloor
        let mut pos = r.position_in_bits();
        r.set_position_in_bits((pos + 7) & !7);
        println!("  Layout2Wcs cc={cc} 后 seekFloor @{}", r.position_in_bits());
        // fixed_double1/2: seekFloor + raw double
        let d1 = r.main_mut().read_raw_double();
        let d2 = r.main_mut().read_raw_double();
        println!("  fixed_double1={d1} fixed_double2={d2} @{}", r.position_in_bits());
        // 软指针
        let flag = r.main_mut().read_byte();
        println!("  软指针flag=0x{flag:02x} @{}", r.position_in_bits());
        if flag & 1 != 0 { let cnt = r.main_mut().read_byte() as usize; for _ in 0..cnt { let _ = r.main_mut().read_handle(); } }
        if flag & 2 != 0 { let cnt = r.main_mut().read_byte() as usize; for _ in 0..cnt { let _ = r.main_mut().read_handle(); } }
        // 字段容器
        let fc = r.main_mut().read_bit_long();
        println!("  字段容器 count={fc} @{}", r.position_in_bits());
        // 起点/终点 BD×3（流序 Y,Z,X）
        let y1 = r.main_mut().read_bit_double(); let z1 = r.main_mut().read_bit_double(); let x1 = r.main_mut().read_bit_double();
        let y2 = r.main_mut().read_bit_double(); let z2 = r.main_mut().read_bit_double(); let x2 = r.main_mut().read_bit_double();
        println!("  起点=({x1:.2},{y1:.2},{z1:.2}) 终点=({x2:.2},{y2:.2},{z2:.2})");
    }
}
