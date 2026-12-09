//! 诊断：找 tail[0]（疑似样式ID）值对应的对象（STYLE 表 / 图层表 / objects）。
//! 用法：cargo run -p cadcraft-cli --example dump_handles -- <图纸.dwg>
use std::env;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(&bytes), acadrust::DwgReadOptions::failsafe())
        .read_with_stats()
        .unwrap();
    let doc = &outcome.document;

    println!("=== STYLE 表（十进制 handle）===");
    for s in doc.text_styles.iter() {
        println!("  {} name={} font={:?} big={:?}", s.handle.value(), s.name, s.font_file, s.big_font_file);
    }
    println!("=== LAYER 表（十进制 handle）===");
    for l in doc.layers.iter() {
        println!("  {} name={}", l.handle.value(), l.name);
    }
    // 目标 handle（tail[0] 观察值）
    let targets = [103u64, 5, 406, 306, 603, 196, 67, 324, 132, 8, 261];
    println!("\n=== 目标 handle 对应对象（objects 区）===");
    for t in targets {
        match doc.objects.get(&acadrust::types::Handle::new(t)) {
            Some(o) => {
                let name = match o {
                    acadrust::objects::ObjectType::Unknown { type_name, .. } => type_name.clone(),
                    acadrust::objects::ObjectType::ProxyObject(p) => format!("Proxy({})", p.class_id),
                    other => format!("{:?}", std::mem::discriminant(other)),
                };
                println!("  {} -> object {}", t, name);
            }
            None => println!("  {} -> (objects 区无)", t),
        }
    }
}
