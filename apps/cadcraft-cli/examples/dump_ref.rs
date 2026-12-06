use std::env; use std::fs; use std::path::PathBuf;
use std::io::Cursor;
use acadrust::entities::EntityType;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
use std::collections::BTreeMap;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    // 所有实体 handle -> (类型, 首点坐标)
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(bytes.clone()), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let mut refs: BTreeMap<u64, (String, f64, f64)> = BTreeMap::new();
    for e in outcome.document.entities() {
        let (h, tag, x, y) = match &e {
            EntityType::Line(l) => (l.common.handle.value(), "Line".to_string(), l.start.x, l.start.y),
            EntityType::Insert(i) => (i.common.handle.value(), format!("Insert:{}", i.block_name), i.insert_point.x, i.insert_point.y),
            EntityType::Viewport(v) => (v.common.handle.value(), "Viewport".to_string(), v.common.handle.value() as f64, 0.0),
            EntityType::Text(t) => (t.common.handle.value(), "Text".to_string(), t.common.handle.value() as f64, 0.0),
            EntityType::Circle(c) => (c.common.handle.value(), "Circle".to_string(), c.center.x, c.center.y),
            EntityType::Unknown(u) => (u.common.handle.value(), format!("UNK:{}", u.dxf_name), 0.0, 0.0),
            EntityType::Extended(x) => { let n = match &x.data { acadrust::entities::ExtendedEntityData::Proxy(p)=>p.dxf_subclass.clone(), _=>"Ext".into()}; (x.common.handle.value(), format!("EXT:{}",n), 0.0, 0.0) }
            _ => continue,
        };
        refs.insert(h, (tag, x, y));
    }
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        let x0 = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let sp = f.fixed_fields.get(3).cloned().unwrap_or_default();
        let sph = u64::from_str_radix(sp.trim(), 16).unwrap_or(0);
        let (tag, rx, ry) = refs.get(&sph).cloned().unwrap_or(("(无)".into(), 0.0, 0.0));
        // tail 里的大数 ÷2^39
        let ys: Vec<f64> = f.tail_fields.iter().filter_map(|s| s.parse::<f64>().ok()).filter(|v| v.abs()>1e14).map(|v| v/549755813888.0).collect();
        println!("{} {} X={:8.1} 软指针{:X}->{:<16} 参考XY=({:8.1},{:8.1}) tail大数Y={:?}", e.dxf_class, e.handle, x0, sph, tag, rx, ry, ys);
    }
}
