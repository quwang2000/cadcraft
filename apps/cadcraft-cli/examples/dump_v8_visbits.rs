use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;

// 复刻 common data 读法到 visual 前（plotstyle 结束 @144），dump @144 起 80bit 原始位。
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
        let p = r.position_in_bits();
        println!("=== {} {:X}: visual start @{} ===", class, e.handle, p);
        let mut bits = String::new();
        for i in 0..80 {
            let b = r.read_bit();
            bits.push(if b { '1' } else { '0' });
            if i % 8 == 7 { bits.push(' '); }
        }
        println!("  bits: {}", bits);
        println!("  hex : {}", bits.split(' ').filter(|s| !s.is_empty()).map(|s| {
            let mut v = 0u8; for ch in s.chars() { v = (v << 1) | if ch == '1' { 1 } else { 0 }; }
            format!("{:02X}", v)
        }).collect::<Vec<_>>().join(" "));
    }
}
