//! 诊断：dump TCH_SHEET 经过 attach 后的 segments（表格边框线段是否生成）。
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::{EntityKind, Space};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).unwrap();
    for e in d.model.iter() {
        if let EntityKind::Tianzheng(t) = &e.kind {
            if t.class_name == "TCH_SHEET" {
                println!("TCH_SHEET h={} segments={} texts={}", e.handle.hex(), t.segments.len(), t.texts.len());
                for s in t.segments.iter().take(6) {
                    println!("  seg ({:.0},{:.0})->({:.0},{:.0})", s.0, s.1, s.3, s.4);
                }
                for tx in t.texts.iter().take(2) {
                    println!("  text ({:.0},{:.0}) {:?}", tx.x, tx.y, tx.text);
                }
            }
        }
    }
    let _ = Space::Model;
}
