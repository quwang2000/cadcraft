use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_doc::{entity_bounds, EntityKind};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).unwrap();
    // 图 01 范围（A2P 46031）
    let (x0, x1) = (-254614.0, -170622.0);
    let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for e in d.model.iter() {
        let b = entity_bounds(&d, e, 0);
        if b.max.x < x0 || b.min.x > x1 { continue; }  // 不相交跳过
        let k = match &e.kind {
            EntityKind::Insert(i) => format!("Insert:{}", i.block),
            EntityKind::Tianzheng(t) => format!("天正:{}", t.class_name),
            EntityKind::MText(_) => "MText(普通)".into(),
            EntityKind::Text(_) => "Text(普通)".into(),
            EntityKind::Unknown(_) => "Unknown".into(),
            other => format!("{:?}", std::mem::discriminant(other)).chars().take(30).collect(),
        };
        *kinds.entry(k).or_default() += 1;
    }
    println!("=== 图01 范围（X {}~{}）内的实体 ===", x0, x1);
    for (k, c) in &kinds { println!("  {k}: {c}"); }
}
