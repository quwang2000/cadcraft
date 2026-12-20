use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion; use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" { continue; }
        if n >= 2 { break; }
        let total_bits = (e.raw_data.len() as i64)*8 - e.handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos); let _ = br.read_bit();
        let mut length = flag_pos - 16; br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 { length -= 16; br.set_position_in_bits(length); str_size &= 0x7fff; str_size += ((br.read_raw_ushort() as i64)&0xffff)<<15; }
        let text_start = length - str_size;
        println!("COLUMN {:X} main流 {}bit:", e.handle, text_start);
        // 扫描 BD double 找截面尺寸（几十~几百 mm）
        let bd = |bit: i64| { let mut r = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032); r.set_position_in_bits(bit); let v = r.read_bit_double(); (v, r.position_in_bits()-bit) };
        let mut i = 0i64;
        let mut last = -64i64;
        while i < text_start {
            let (v, sz) = bd(i);
            if v.is_finite() && v.abs() > 30.0 && v.abs() < 1e5 && (i - last) >= 40 {
                println!("  @bit{} = {:.2}", i, v);
                last = i;
            }
            i += 1;
        }
        n += 1;
    }
}
