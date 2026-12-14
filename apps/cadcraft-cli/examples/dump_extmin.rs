//! 验证：天正真正格式位置点 + EXTMIN = 绝对坐标
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{extract_position_v9, read_tianzheng};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(std::io::Cursor::new(&bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let extmin = outcome.document.model_space_extents_min;
    println!("EXTMIN = ({:.1}, {:.1}, {:.1})", extmin.x, extmin.y, extmin.z);
    let ta = read_tianzheng(&bytes).unwrap();
    let mut n = 0;
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_TEXT") { continue; }
        if n >= 8 { break; }
        if let Some((x, y, z)) = extract_position_v9(&e.raw_data) {
            println!("TCH_TEXT h={:X} 位置点=({:.1},{:.1},{:.1})  +EXTMIN=({:.1},{:.1},{:.1})", e.handle, x, y, z, x+extmin.x, y+extmin.y, z+extmin.z);
        } else {
            println!("TCH_TEXT h={:X} 位置点=None", e.handle);
        }
        n += 1;
    }
}
