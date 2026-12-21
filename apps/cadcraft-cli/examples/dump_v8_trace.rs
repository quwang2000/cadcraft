use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;

// 完整复刻 read_common_entity_data（AC1032=R2018 路径），每个字段 dump 位位置+值，
// 对比墙(读对) vs 文字(读错) 找到第一个分叉字段。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        let total = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        println!("=== {} {:X} (raw {} bytes, handle_bits {}) ===", class, e.handle, e.raw_data.len(), e.handle_bits);
        let ot = r.read_object_type();
        println!("  object_type={} pos={}", ot, r.position_in_bits());
        let common = obj.read_common_data(&mut r, ot);
        println!("  common_data handle={:X} pos={}", common.handle, r.position_in_bits());
        let has_graphic = r.read_bit();
        let mut gs_val = 0i64;
        if has_graphic { gs_val = r.read_bit_long_long(); let _ = r.read_bytes(gs_val.max(0) as usize); }
        println!("  has_graphic={} graphic_size={} pos={}", has_graphic, gs_val, r.position_in_bits());
        let em = r.main_mut().read_2bits();
        if em == 0 { let _ = r.read_handle(); }
        println!("  entity_mode={} pos={}", em, r.position_in_bits());
        let rc = r.read_bit_long();
        for _ in 0..rc.max(0) { let _ = r.read_handle(); }
        println!("  reactor_count={} pos={}", rc, r.position_in_bits());
        let noxd = r.read_bit();
        if !noxd { let _ = r.read_handle(); }
        println!("  no_xdic={} pos={}", noxd, r.position_in_bits());
        let ds = r.read_bit();
        println!("  has_ds_data={} pos={}", ds, r.position_in_bits());
        let (_color, _tr, hch) = r.read_en_color();
        if hch { let _ = r.read_handle(); }
        println!("  color_handle={} pos={}", hch, r.position_in_bits());
        let _ltscale = r.read_bit_double();
        println!("  ltscale pos={}", r.position_in_bits());
        let _layer = r.read_handle();
        println!("  layer pos={}", r.position_in_bits());
        let lf = r.main_mut().read_2bits();
        if lf == 0b11 { let _ = r.read_handle(); }
        println!("  linetype_flags={} pos={}", lf, r.position_in_bits());
        let mf = r.main_mut().read_2bits();
        if mf == 0b11 { let _ = r.read_handle(); }
        let _shadow = r.read_byte();
        println!("  material_flags={} pos={}", mf, r.position_in_bits());
        let pf = r.main_mut().read_2bits();
        if pf == 0b11 { let _ = r.read_handle(); }
        println!("  plotstyle_flags={} pos={}", pf, r.position_in_bits());
        let full = r.read_bit();
        let full_h = if full { r.read_handle() } else { 0 };
        let face = r.read_bit();
        let face_h = if face { r.read_handle() } else { 0 };
        let edge = r.read_bit();
        let edge_h = if edge { r.read_handle() } else { 0 };
        println!("  visual full={}:{:X} face={}:{:X} edge={}:{:X} pos={}", full, full_h, face, face_h, edge, edge_h, r.position_in_bits());
        let invis = r.read_bit_short();
        let lw = r.read_byte();
        println!("  invis={} lw={} pos={}", invis, lw, r.position_in_bits());
    }
}
