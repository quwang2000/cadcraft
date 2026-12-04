//! dump 指定块定义的内容（实体类型 + 文字/属性内容）。
//! 用法：cargo run -p cadcraft-cli --example dump_block -- <图纸.dwg> <块名...>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::EntityKind;

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let names: Vec<String> = args.collect();
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    for (name, b) in d.blocks.iter() {
        if !names.is_empty() && !names.iter().any(|n| name.eq_ignore_ascii_case(n)) {
            continue;
        }
        println!("=== 块 {name}（{} 实体）===", b.entities.len());
        let mut kinds = std::collections::BTreeMap::new();
        for e in b.entities.iter() {
            *kinds.entry(format!("{:?}", e.kind.type_name())).or_insert(0usize) += 1;
        }
        for (k, c) in kinds {
            println!("  {k}: {c}");
        }
        for e in b.entities.iter() {
            match &e.kind {
                EntityKind::Text(t) => println!("    TEXT {:?} h={:.1}", t.value, t.height),
                EntityKind::Insert(i) => {
                    println!("    INSERT {:?} at {:?}", i.block, i.insert);
                    for a in &i.attribs {
                        println!("      ATTRIB tag={:?} val={:?}", a.tag, a.text.value);
                    }
                }
                _ => {}
            }
        }
    }
}
