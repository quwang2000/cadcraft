use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let total_bits = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total_bits - e.handle_bits);
        r.read_object_type();
        let h = r.main_mut().read_handle(); r.set_ref_handle(h);
        // EED
        loop { let sz = r.read_bit_short(); if sz <= 0 { break; } let _ = r.main_mut().read_handle(); let _ = r.read_bytes(sz as usize); }
        // graphic
        if r.read_bit() { let gs = r.read_bit_long_long(); let _ = r.read_bytes(gs as usize); }
        // entity mode
        let em = r.main_mut().read_2bits();
        if em == 0 { let _ = r.read_handle(); }
        // reactor
        let rc = r.read_bit_long(); for _ in 0..rc { let _ = r.read_handle(); }
        // xdictionary
        if !r.read_bit() { let _ = r.read_handle(); }
        // has_ds_data
        let _ = r.read_bit();
        // color
        let (_, _, has_ch) = r.read_en_color(); if has_ch { let _ = r.read_handle(); }
        // linetype scale
        let _ = r.read_bit_double();
        // layer
        let _ = r.read_handle();
        // linetype flags
        if r.main_mut().read_2bits() == 0b11 { let _ = r.read_handle(); }
        // material
        if r.main_mut().read_2bits() == 0b11 { let _ = r.read_handle(); }
        // shadow
        let _ = r.read_byte();
        // plotstyle
        if r.main_mut().read_2bits() == 0b11 { let _ = r.read_handle(); }
        // visual style ×3
        for _ in 0..3 { if r.read_bit() { let _ = r.read_handle(); } }
        // invis
        let _ = r.read_bit_short();
        // lineweight
        let _ = r.read_byte();
        // proxy fields
        let class_id = r.read_bit_long();
        let subclass = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); // dwg + maintenance version
        let _ = r.read_bit(); // from_dxf
        let pos = r.main_mut().position_in_bits();
        let ver = r.main_mut().read_byte();
        println!("WALL {:X}: class_id={} subclass={:?} 前导后@bit{} TEntityBase version={}", e.handle, class_id, subclass, pos, ver);
        break;
    }
}
