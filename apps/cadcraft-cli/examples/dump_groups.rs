//! dump 组（Group）成员，找「图框 INSERT + 天正实体」的分组。
//! 用法：cargo run -p cadcraft-cli --example dump_groups -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::EntityKind;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    println!("组 {} 个", d.groups.len());
    for g in &d.groups {
        if g.members.len() < 2 {
            continue;
        }
        // 成员里是否含图框 INSERT（A2P/A3P）
        let mut has_frame = false;
        let mut has_tz = false;
        let mut frame_names = Vec::new();
        let mut tz_count = 0usize;
        for h in &g.members {
            if let Some(e) = d.model.get(*h) {
                match &e.kind {
                    EntityKind::Insert(i) => {
                        let up = i.block.to_ascii_uppercase();
                        if up.contains("A2") || up.contains("A3") {
                            has_frame = true;
                            frame_names.push(i.block.clone());
                        }
                    }
                    EntityKind::Tianzheng(_) => {
                        has_tz = true;
                        tz_count += 1;
                    }
                    _ => {}
                }
            }
        }
        if has_frame || has_tz {
            println!("组 {:?} members={} 图框={:?} 天正={} 描述={:?}", g.name, g.members.len(), frame_names, tz_count, g.description);
        }
    }
}
