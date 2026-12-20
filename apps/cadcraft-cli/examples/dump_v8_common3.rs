use std::env; use std::path::PathBuf; use std::collections::HashMap;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::merged_reader::DwgMergedReader;
use acadrust::io::dwg::dwg_stream_readers::object_reader::DwgObjectReader;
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
        let total = (e.raw_data.len() as i64) * 8;
        let mut r = DwgMergedReader::new(e.raw_data.clone(), DxfVersion::AC1032, total - e.handle_bits);
        let obj = DwgObjectReader::new(Vec::new(), DxfVersion::AC1032, HashMap::new()).unwrap();
        let ot = r.read_object_type();
        let before = r.position_in_bits();
        let cd = obj.read_common_entity_data(&mut r, ot);
        let after = r.position_in_bits();
        println!("{} {:X}: common 消耗 {}bit ({}..{}) layer={} ltscale={} lw={}",
            class, e.handle, after-before, before, after, cd.layer_handle, cd.linetype_scale, cd.line_weight);
        // 手抄 proxy fields（跟 from_raw 一样）
        let cid = r.read_bit_long();
        let sub = r.read_variable_text();
        let _ = r.read_bit_long(); let _ = r.read_bit_long(); let _ = r.read_bit();
        let pos = r.position_in_bits();
        let ver = r.main_mut().read_byte();
        println!("  class_id={cid} subclass_len={} version={ver} @{pos}", sub.len());
    }
}
