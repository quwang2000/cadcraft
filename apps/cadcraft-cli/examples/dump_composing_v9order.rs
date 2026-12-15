//! 诊断：复刻 extract_position_v9 的精确读取序列（type+ver+d08+d10+ver_text+flag），
//! 然后扫描 byte∈5..=30，对每个候选读 3 个 BD double，打印两种解释 (a,b,c)/(c,a,b)。
//! 用来确定符号类(版本16)的 Point3d 序列化顺序。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") {
            continue;
        }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let ver_entity = br.read_byte();
        let d08 = br.read_bit_double();
        let d10 = br.read_bit_double();
        let ver_text = br.read_byte();
        let flag = br.read_byte();
        let base = br.position_in_bits();
        println!(
            "=== h={:X} tc_after_type_pos={} ver_entity={} d08={} d10={} ver_text={} flag={} base={} ===",
            e.handle, base, ver_entity, d08, d10, ver_text, flag, base
        );
        // 扫描（同 extract_position_v9）
        for off in 0..256 {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if !(5..=30).contains(&b) {
                continue;
            }
            let a = br.read_bit_double();
            let bb = br.read_bit_double();
            let c = br.read_bit_double();
            // 两种解释
            let direct = (a, bb, c); // (X,Y,Z) 直读
            let reorder = (c, a, bb); // (Y,Z,X)->(X,Y,Z)
            let ok_direct = direct.0.is_finite() && direct.1.is_finite() && direct.2.is_finite()
                && (direct.0.abs() > 1.0 || direct.1.abs() > 1.0)
                && direct.0.abs() < 1e7 && direct.1.abs() < 1e7;
            let ok_reorder = reorder.0.is_finite() && reorder.1.is_finite() && reorder.2.is_finite()
                && (reorder.0.abs() > 1.0 || reorder.1.abs() > 1.0)
                && reorder.0.abs() < 1e7 && reorder.1.abs() < 1e7;
            if ok_direct || ok_reorder {
                println!(
                    "  off={} byte={} direct(X,Y,Z)=({:.1},{:.1},{:.1}){} reorder=(X,Y,Z)=({:.1},{:.1},{:.1}){}",
                    off, b,
                    direct.0, direct.1, direct.2, if ok_direct { " ✓" } else { "" },
                    reorder.0, reorder.1, reorder.2, if ok_reorder { " ✓" } else { "" },
                );
            }
        }
    }
}
