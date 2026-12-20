use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let total = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let _ = obj.read_common_entity_data(&mut r, ot);
        let _ = r.read_bit_long(); let _ = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        let v = r.main_mut().read_byte();
        let fv = r.main_mut().read_byte();
        println!("WALL {:X}: version={v} 字段版本={fv}，@286 起 40 bit:", e.handle);
        let mut bits = String::new();
        for k in 0..40 {
            let p = r.main_mut().position_in_bits();
            let bit = r.main_mut().read_bit();
            bits.push(if bit { '1' } else { '0' });
            if k % 8 == 7 { bits.push(' '); }
        }
        println!("  {bits}");
        break;
    }
}
