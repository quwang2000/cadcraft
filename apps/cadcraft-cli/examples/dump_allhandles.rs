use std::env; use std::fs; use std::path::PathBuf;
use std::io::Cursor;
use acadrust::entities::EntityType;

fn row(e: &EntityType) -> Option<(u64, String)> {
    use EntityType::*;
    let (h, tag) = match e {
        Unknown(u) => (u.common.handle.value(), format!("UNK:{}", u.dxf_name)),
        Extended(x) => { let n = match &x.data { acadrust::entities::ExtendedEntityData::Proxy(p) => p.dxf_subclass.clone(), _ => "Ext".into() }; (x.common.handle.value(), format!("EXT:{}", n)) }
        Viewport(v) => (v.common.handle.value(), "Viewport".into()),
        Insert(i) => (i.common.handle.value(), format!("Insert:{}", i.block_name)),
        Line(l) => (l.common.handle.value(), format!("Line:{}", l.common.layer)),
        Text(t) => (t.common.handle.value(), "Text".into()),
        MText(m) => (m.common.handle.value(), "MText".into()),
        Circle(c) => (c.common.handle.value(), "Circle".into()),
        Arc(a) => (a.common.handle.value(), "Arc".into()),
        LwPolyline(l) => (l.common.handle.value(), "LwPolyline".into()),
        Polyline(p) => (p.common.handle.value(), "Polyline".into()),
        Solid(s) => (s.common.handle.value(), "Solid".into()),
        Point(p) => (p.common.handle.value(), "Point".into()),
        BlockEnd(b) => (b.common.handle.value(), "BlockEnd".into()),
        Leader(l) => (l.common.handle.value(), "Leader".into()),
        MultiLeader(m) => (m.common.handle.value(), "MultiLeader".into()),
        _ => return None,
    };
    Some((h, tag))
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let mut hmap: std::collections::BTreeMap<u64, String> = std::collections::BTreeMap::new();
    for e in outcome.document.entities() { if let Some((h, t)) = row(&e) { hmap.entry(h).or_insert(t); } }
    // 软指针候选（hex 解释）
    let cand: [u64; 6] = [0x100, 0x105, 0x506, 0x601, 0x603, 0x808];
    for h in cand { println!("handle {:08X} -> {}", h, hmap.get(&h).map(|s| s.as_str()).unwrap_or("(无)")); }
    println!("--- 所有 Insert ---");
    for (h, t) in &hmap { if t.starts_with("Insert") { println!("{:08X} {}", h, t); } }
    println!("--- 所有 Viewport ---");
    for (h, t) in &hmap { if t == "Viewport" { println!("{:08X} {}", h, t); } }
}
