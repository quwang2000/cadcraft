use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_doc::EntityKind;
use std::collections::BTreeMap;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    // 统计每类 Tianzheng 实体的提取状态
    #[derive(Default)]
    struct Stat { n: usize, seg: usize, cir: usize, poly: usize, text: usize, empty: usize }
    let mut m: BTreeMap<String, Stat> = BTreeMap::new();
    for e in d.model.iter() {
        if let EntityKind::Tianzheng(t) = &e.kind {
            let s = m.entry(t.class_name.clone()).or_default();
            s.n += 1;
            if !t.segments.is_empty() { s.seg += 1; }
            if !t.circles.is_empty() { s.cir += 1; }
            if !t.polys.is_empty() { s.poly += 1; }
            if !t.texts.is_empty() { s.text += 1; }
            if t.segments.is_empty() && t.circles.is_empty() && t.polys.is_empty() && t.texts.is_empty() { s.empty += 1; }
        }
    }
    println!("{:24} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5}", "类名", "总数", "段", "圆", "填充", "文字", "全空");
    for (k, s) in &m {
        println!("{:24} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5}", k, s.n, s.seg, s.cir, s.poly, s.text, s.empty);
    }
    println!("\n共 {} 类 {} 个 Tianzheng 实体", m.len(), m.values().map(|s| s.n).sum::<usize>());
}
