use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;

// 复刻 common data 读法到 lw 结束，dump 其后 96bit 原始位 + 逐字段重读 class_id 区。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        let total = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_data(&mut r, ot);
        let has_graphic = r.read_bit();
        if has_graphic { let gs = r.read_bit_long_long(); let _ = r.read_bytes(gs.max(0) as usize); }
        let em = r.main_mut().read_2bits();
        if em == 0 { let _ = r.read_handle(); }
        let rc = r.read_bit_long();
        for _ in 0..rc.max(0) { let _ = r.read_handle(); }
        let noxd = r.read_bit();
        if !noxd { let _ = r.read_handle(); }
        let _ = r.read_bit();
        let (_c, _t, hch) = r.read_en_color();
        if hch { let _ = r.read_handle(); }
        let _ = r.read_bit_double();
        let _ = r.read_handle();
        let lf = r.main_mut().read_2bits();
        if lf == 0b11 { let _ = r.read_handle(); }
        let mf = r.main_mut().read_2bits();
        if mf == 0b11 { let _ = r.read_handle(); }
        let _ = r.read_byte();
        let pf = r.main_mut().read_2bits();
        if pf == 0b11 { let _ = r.read_handle(); }
        let full = r.read_bit(); if full { let _ = r.read_handle(); }
        let face = r.read_bit(); if face { let _ = r.read_handle(); }
        let edge = r.read_bit(); if edge { let _ = r.read_handle(); }
        let invis = r.read_bit_short();
        let lw = r.read_byte();
        let p = r.position_in_bits();
        println!("=== {} {:X}: visual(full={} face={} edge={}) invis={} lw={} common_end={} ===",
            class, e.handle, full, face, edge, invis, lw, p);
        // dump p 起 96bit 原始位（从 main 流）
        let mut bits = String::new();
        for i in 0..96 {
            let b = r.read_bit();
            bits.push(if b { '1' } else { '0' });
            if i % 8 == 7 { bits.push(' '); }
        }
        println!("  @{} bits: {}", p, bits);
        // 重新读 p 起：class_id(bit_long) + sub(variable_text) + ver×2 + from_dxf + version
        r.set_position_in_bits(p);
        let cid = r.read_bit_long();
        let sub = r.read_variable_text();
        let dv = r.read_bit_long();
        let mv = r.read_bit_long();
        let fd = r.read_bit();
        let ver = r.main_mut().read_byte();
        let fv = if ver > 8 { r.main_mut().read_byte() } else { 0 };
        println!("  class_id={} sub='{}' dwg_ver={} maint_ver={} from_dxf={} version={} fv={} @{}",
            cid, sub, dv, mv, fd, ver, fv, r.position_in_bits());
    }
}
