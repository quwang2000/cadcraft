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
        let flag = r.main_mut().read_byte();
        if flag & 1 != 0 { let c = r.main_mut().read_byte(); for _ in 0..c { let _ = r.main_mut().read_handle(); } }
        if flag & 2 != 0 { let c = r.main_mut().read_byte(); for _ in 0..c { let _ = r.main_mut().read_handle(); } }
        let fc = r.main_mut().read_bit_long();
        for _ in 0..fc { let _ty = r.main_mut().read_raw_char(); }
        // XDataMap/GUID 在 text 流，跳过 main。+0x120 标志 + +0x108 版本标志
        let f120 = r.main_mut().read_byte();
        let f108 = r.main_mut().read_byte();
        println!("WALL {:X}: version={v} 软指针flag={flag} 字段容器={fc} +0x120={f120} +0x108={f108} @{}", e.handle, r.position_in_bits());
        // 起点 Point3d
        let y = r.main_mut().read_bit_double(); let z = r.main_mut().read_bit_double(); let x = r.main_mut().read_bit_double();
        println!("  起点=({x:.1},{y:.1},{z:.1})");
        let y2 = r.main_mut().read_bit_double(); let z2 = r.main_mut().read_bit_double(); let x2 = r.main_mut().read_bit_double();
        println!("  终点=({x2:.1},{y2:.1},{z2:.1})");
        break;
    }
}
