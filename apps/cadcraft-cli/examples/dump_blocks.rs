//! dump 块定义列表，找「目录/图签/图幅」块。
//! 用法：cargo run -p cadcraft-cli --example dump_blocks -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    println!("=== 块定义 {} 个 ===", d.blocks.len());
    for (name, b) in d.blocks.iter() {
        let ents = b.entities.len();
        let mark = if name.contains("目录") || name.contains("图签") || name.to_ascii_uppercase().contains("A2") || name.to_ascii_uppercase().contains("A3") || name.contains("索引") {
            "  ★"
        } else {
            ""
        };
        println!("  {name}  (实体 {ents}){mark}");
    }
}
