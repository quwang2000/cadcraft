use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::types::DxfVersion;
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
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total);
        println!("{} {:X} raw={}B handle_bits={} main={}bit", class, e.handle, e.raw_data.len(), e.handle_bits, total);
        r.read_object_type(); println!("  object_type @{}", r.position_in_bits());
        let h = r.main_mut().read_handle(); r.set_ref_handle(h); println!("  handle={h:X} @{}", r.position_in_bits());
        loop { let sz = r.read_bit_short(); if sz <= 0 { println!("  EED end sz={sz} @{}", r.position_in_bits()); break; } let _ = r.main_mut().read_handle(); let _ = r.read_bytes(sz as usize); println!("  EED sz={sz} @{}", r.position_in_bits()); }
        if r.read_bit() { let gs = r.read_bit_long_long(); let _ = r.read_bytes(gs as usize); println!("  graphic gs={gs} @{}", r.position_in_bits()); } else { println!("  no graphic @{}", r.position_in_bits()); }
        let em = r.main_mut().read_2bits(); if em == 0 { let _ = r.read_handle(); } println!("  entity_mode={em} @{}", r.position_in_bits());
        let rc = r.read_bit_long(); for _ in 0..rc { let _ = r.read_handle(); } println!("  reactor={rc} @{}", r.position_in_bits());
        let noxd = r.read_bit(); if !noxd { let _ = r.read_handle(); } println!("  xdic noxd={noxd} @{}", r.position_in_bits());
        let _ = r.read_bit(); println!("  ds_data @{}", r.position_in_bits());
        let (_, _, hch) = r.read_en_color(); if hch { let _ = r.read_handle(); } println!("  color @{}", r.position_in_bits());
        let _ = r.read_bit_double(); println!("  ltscale @{}", r.position_in_bits());
        let _ = r.read_handle(); println!("  layer @{}", r.position_in_bits());
        let lf = r.main_mut().read_2bits(); if lf == 0b11 { let _ = r.read_handle(); } println!("  ltype={lf} @{}", r.position_in_bits());
        let mf = r.main_mut().read_2bits(); if mf == 0b11 { let _ = r.read_handle(); } println!("  material={mf} @{}", r.position_in_bits());
        let _ = r.read_byte(); println!("  shadow @{}", r.position_in_bits());
        let pf = r.main_mut().read_2bits(); if pf == 0b11 { let _ = r.read_handle(); } println!("  plotstyle={pf} @{}", r.position_in_bits());
        for _ in 0..3 { if r.read_bit() { let _ = r.read_handle(); } } println!("  visual @{}", r.position_in_bits());
        let _ = r.read_bit_short(); println!("  invis @{}", r.position_in_bits());
        let _ = r.read_byte(); println!("  lineweight @{}", r.position_in_bits());
        let cid = r.read_bit_long(); println!("  class_id={cid} @{}", r.position_in_bits());
        let sub = r.read_variable_text(); println!("  subclass={sub:?} @{}", r.position_in_bits());
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        let pos = r.position_in_bits();
        let ver = r.main_mut().read_byte();
        println!("  => TEntityBase version={ver} @{pos}");
    }
}
