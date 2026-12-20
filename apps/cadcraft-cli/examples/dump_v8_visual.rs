use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::types::DxfVersion;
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
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total);
        // 快进到 visual：直接跳过前面字段（用 read_common_entity_data 会错位，这里手抄 common2 的字段序列到 visual 前）
        r.read_object_type();
        let h = r.main_mut().read_handle(); r.set_ref_handle(h);
        loop { let sz = r.read_bit_short(); if sz <= 0 { break; } let _ = r.main_mut().read_handle(); let _ = r.read_bytes(sz as usize); }
        if r.read_bit() { let gs = r.read_bit_long_long(); let _ = r.read_bytes(gs as usize); }
        let em = r.main_mut().read_2bits(); if em == 0 { let _ = r.read_handle(); }
        let rc = r.read_bit_long(); for _ in 0..rc { let _ = r.read_handle(); }
        let noxd = r.read_bit(); if !noxd { let _ = r.read_handle(); }
        let _ = r.read_bit();
        let (_, _, hch) = r.read_en_color(); if hch { let _ = r.read_handle(); }
        let _ = r.read_bit_double();
        let _ = r.read_handle();
        let lf = r.main_mut().read_2bits(); if lf == 0b11 { let _ = r.read_handle(); }
        let mf = r.main_mut().read_2bits(); if mf == 0b11 { let _ = r.read_handle(); }
        let _ = r.read_byte();
        let pf = r.main_mut().read_2bits(); if pf == 0b11 { let _ = r.read_handle(); }
        // visual 字段 @ 这里
        println!("{} {:X} visual @{}", class, e.handle, r.position_in_bits());
        for i in 0..3 {
            let p0 = r.position_in_bits();
            let f = r.read_bit();
            if f {
                let hv = r.read_handle();
                println!("  flag{i}=1 handle={hv:X} @{p0}->{}", r.position_in_bits());
            } else {
                println!("  flag{i}=0 @{p0}->{}", r.position_in_bits());
            }
        }
    }
}
