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
        let before = r.position_in_bits();
        let c = obj.read_common_entity_data(&mut r, ot);
        let after = r.position_in_bits();
        println!("WALL {:X}: common 消耗 {}bit ({}..{}) layer_handle={} color={:?} ltscale={} lw={} material={:?} plotstyle={:?}",
            e.handle, after-before, before, after, c.layer_handle, c.color, c.linetype_scale, c.line_weight, c.material_handle, c.plotstyle_handle);
        // 继续读 proxy fields
        let cid = r.read_bit_long();
        let sub = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        let pos = r.position_in_bits();
        let ver = r.main_mut().read_byte();
        println!("  class_id={cid} subclass={sub:?} TEntityBase@bit{pos} version={ver}");
        break;
    }
}
