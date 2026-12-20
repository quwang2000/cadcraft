use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        let total_bits = (e.raw_data.len() as i64) * 8;
        let handle_start = total_bits - e.handle_bits;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, handle_start);
        let ot = r.read_object_type();
        let pos_after_ot = r.main_mut().position_in_bits();
        let handle = r.read_handle();
        let pos_after_handle = r.main_mut().position_in_bits();
        println!("WALL {:X} raw={}B handle_bits={} handle_start={}", e.handle, e.raw_data.len(), e.handle_bits, handle_start);
        println!("  object_type={} @bit{}  handle={} @bit{}", ot, pos_after_ot, handle, pos_after_handle);
        n += 1;
    }
}
