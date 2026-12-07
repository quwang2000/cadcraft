use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    println!("天正实体 {} 个，类分布：", ta.len());
    let mut m: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for e in &ta { *m.entry(e.dxf_class.clone()).or_default() += 1; }
    for (k, v) in &m { println!("  {}: {}", k, v); }
    // 标准实体
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    println!("标准实体 {} 个", d.model.len());
}
