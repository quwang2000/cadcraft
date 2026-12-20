use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_floor_poly_v8, extract_position_v9};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if !["TCH_APRON","TCH_ASCENT","TCH_SLAB","TCH_STEP"].contains(&e.dxf_class.as_str()) { continue; }
        let pos = extract_position_v9(&e.raw_data);
        let poly = extract_floor_poly_v8(&e.raw_data, e.handle_bits);
        println!("{} {:X}: pos={:?} floor_poly={:?}", e.dxf_class, e.handle, pos, poly.as_ref().map(|p| p.len()));
        // 手动算 text_start
        let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos); let f = br.read_bit();
        let mut length = flag_pos - 16; br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 { length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff; str_size += ((br.read_raw_ushort() as i64)&0xffff)<<15; }
        let text_start = length - str_size;
        println!("  flag={} text_start={}bit", f, text_start);
    }
}
