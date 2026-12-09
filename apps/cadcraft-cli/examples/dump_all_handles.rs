use std::env; use std::fs; use std::io::Cursor; use std::path::PathBuf;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(&bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let doc = &outcome.document;
    let mut all: Vec<(u64, String)> = Vec::new();
    for (h, o) in doc.objects.iter() {
        let name = match o {
            acadrust::objects::ObjectType::Unknown { type_name, .. } => type_name.clone(),
            acadrust::objects::ObjectType::ProxyObject(p) => format!("Proxy({})", p.class_id),
            other => format!("{:?}", std::mem::discriminant(other)),
        };
        all.push((h.value(), name));
    }
    all.sort();
    println!("=== 所有 objects handle（{} 个，只显示 < 2000）===", all.len());
    for (h, n) in &all { if *h < 2000 { println!("  {} -> {}", h, n); } }
    let targets = [103u64, 5, 406, 306, 603, 196, 67, 324, 132, 8, 261];
    println!("\n=== 目标 handle 在 objects 区 ===");
    for t in targets {
        let hit = all.iter().find(|(h,_)| *h == t).map(|(_,n)| n.clone());
        println!("  {} -> {:?}", t, hit);
    }
}
