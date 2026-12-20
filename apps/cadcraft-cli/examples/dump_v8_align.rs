use std::env;
use std::path::PathBuf;
use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;

/// 对墙/文字精确读前导，实验 Layout2Wcs 的读法（raw short / +seekFloor / BS），
/// 用墙已知几何（起点 58871.11,28718.47）做标定，找对齐到几何的读法。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_WALL".to_string());
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != class {
            continue;
        }
        if shown >= 3 {
            break;
        }
        shown += 1;
        let total = (e.raw_data.len() as i64) * 8;
        let main_end = total - e.handle_bits;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, main_end);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_entity_data(&mut r, ot);
        let _ = r.read_bit_long(); // class_id
        let _ = r.read_variable_text(); // dxf_subclass
        let _ = r.read_bit_long(); // dwg_version
        let _ = r.read_bit_long(); // maintenance_version
        let _ = r.read_bit(); // from_dxf
        let v = r.main_mut().read_byte();
        let fv = if v > 8 { r.main_mut().read_byte() } else { 0 };
        let after_fv = r.position_in_bits();
        println!("{} {:X}: raw={}B handle_bits={} main_end={}bit  version={v} field_version={fv} @{}",
            class, e.handle, e.raw_data.len(), e.handle_bits, main_end, after_fv);

        // 实验 A：Layout2Wcs 用 raw short(16bit)
        experiment(&mut r, after_fv, "A.raw_short");
    }
}

fn experiment(r: &mut DwgMergedReader, start: i64, tag: &str) {
    r.set_position_in_bits(start);
    // Layout2Wcs: readInt16 raw short
    let cc = r.main_mut().read_raw_short();
    let mut pos1 = r.position_in_bits();
    if cc > 0 {
        let _ = r.main_mut().read_bytes(cc as usize * 2);
        pos1 = r.position_in_bits();
    }
    println!("  [{tag}] Layout2Wcs char_count={cc} @{}", pos1);

    // fixed_double1/2: raw double
    let d1 = r.main_mut().read_raw_double();
    let p2 = r.position_in_bits();
    let d2 = r.main_mut().read_raw_double();
    let p3 = r.position_in_bits();
    println!("  [{tag}] fixed_double1={d1} fixed_double2={d2} @{}..{}", p2, p3);

    // 软指针 flag
    let flag = r.main_mut().read_byte();
    let p4 = r.position_in_bits();
    println!("  [{tag}] 软指针flag=0x{flag:02x} @{}", p4);
    if flag & 1 != 0 {
        let c = r.main_mut().read_byte();
        println!("    list1 count={c}");
        for _ in 0..c {
            let _ = r.main_mut().read_handle();
        }
    }
    if flag & 2 != 0 {
        let c = r.main_mut().read_byte();
        println!("    list2 count={c}");
        for _ in 0..c {
            let _ = r.main_mut().read_handle();
        }
    }
    // 字段容器 count
    let fc = r.main_mut().read_bit_long();
    println!("  [{tag}] 字段容器 count={fc} @{}", r.position_in_bits());
    // 逐个读字段（近似，跳过 read_field_value 细节，只推进）
    for _ in 0..fc {
        let ty = r.main_mut().read_raw_char() as i16;
        skip_field(r, ty);
    }
    let geom_pos = r.position_in_bits();
    // 读几何 Point3d：BD×3（序 Y,Z,X）
    let y = r.main_mut().read_bit_double();
    let z = r.main_mut().read_bit_double();
    let x = r.main_mut().read_bit_double();
    println!("  [{tag}] 几何@{} 起点BD=({x:.2},{y:.2},{z:.2})", geom_pos);
}

fn skip_field(r: &mut DwgMergedReader, ty: i16) {
    match ty {
        0 => { r.main_mut().read_bit(); }
        1 | 2 | 3 => { r.main_mut().read_byte(); }
        4 | 5 => { r.main_mut().read_bit_short(); }
        6 | 7 => { r.main_mut().read_bit_long(); }
        100 => {
            let c = r.main_mut().read_bit_long();
            for _ in 0..c {
                let t = r.main_mut().read_raw_char() as i16;
                skip_field(r, t);
            }
        }
        101 => {}
        200 => { r.main_mut().read_bit_double(); }
        202 | 205 => { r.main_mut().read_bit_double(); r.main_mut().read_bit_double(); r.main_mut().read_bit_double(); }
        201 | 203 | 204 | 206..=210 => { r.main_mut().read_bit_double(); }
        _ => {}
    }
}
