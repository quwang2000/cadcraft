use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::types::DxfVersion;
// 测试 visual 字段不同 flag 数（0/2/3），看哪种让 class_id 和 version 合理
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
        for nflag in [0usize, 2, 3] {
            let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total);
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
            // visual：读 nflag 个 flag
            for _ in 0..nflag { if r.read_bit() { let _ = r.read_handle(); } }
            let inv = r.read_bit_short();
            let lw = r.read_byte();
            let cid = r.read_bit_long();
            let sub = r.read_variable_text();
            let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
            let pos = r.position_in_bits();
            let ver = r.main_mut().read_byte();
            println!("{} {:X} nflag={}: invis={} lw={} class_id={} version={} @{pos}", class, e.handle, nflag, inv, lw, cid, ver);
        }
    }
}
