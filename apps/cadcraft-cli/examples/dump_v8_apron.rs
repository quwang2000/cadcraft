use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_APRON" || e.handle != 0x69D { continue; }
        let total = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_entity_data(&mut r, ot);
        let cid = r.read_bit_long();
        let sub = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        println!("class_id={cid} subclass_len={} @{}", sub.len(), r.position_in_bits());
        // TEntityBase：version byte（v<=1 因为散水 version 小）
        let v = r.main_mut().read_byte();
        println!("TEntityBase version={v} @{}", r.position_in_bits());
        // 软指针（version=0 明文 readHandle / version=1 加密）
        // 顶点数 readInt16（raw short）
        // 先读 version 之后的字段，找顶点数
        let mut p = r.position_in_bits();
        // 尝试：version=0 分支，readHandle(软指针) + readInt16(顶点数)
        let h = r.main_mut().read_handle();
        println!("软指针 handle={h:X} @{}", r.position_in_bits());
        let n = r.main_mut().read_raw_short();
        println!("顶点数 ushort={n} @{}", r.position_in_bits());
        // 读 N 个顶点（readPoint3d BD×3 序 Y,Z,X + readDouble elevation）
        if n > 0 && n < 100 {
            for k in 0..n {
                let y = r.main_mut().read_bit_double();
                let z = r.main_mut().read_bit_double();
                let x = r.main_mut().read_bit_double();
                let el = r.main_mut().read_bit_double();
                println!("  顶点{k}: (X={x:.2}, Y={y:.2}, Z={z:.2}) elevation={el:.2} @{}", r.position_in_bits());
            }
        }
        break;
    }
}
