//! dump 命名对象字典里的天正全局对象 TCH_DBCONFIG（存当前比例 PScale @ +0x18）。
//! 用法：cargo run -p cadcraft-dwg --example dump_dbconfig -- <图纸.dwg>
use std::env;
use std::fs;
use std::io::Cursor;

fn main() {
    let path = env::args().nth(1).expect("dwg 路径");
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(
        Cursor::new(&bytes),
        acadrust::DwgReadOptions::failsafe(),
    )
    .read_with_stats()
    .map_err(|e| format!("DWG: {e}"))
    .unwrap();
    let doc = &outcome.document;

    let nod_handle = doc.header.named_objects_dict_handle;
    println!("NOD handle = {:?}", nod_handle);
    if let Some(acadrust::objects::ObjectType::Dictionary(d)) = doc.objects.get(&nod_handle) {
        println!("NOD 条目 {} 个，含 TCH/CONFIG 的：", d.entries.len());
        for (name, h) in &d.entries {
            let up = name.to_ascii_uppercase();
            if up.contains("TCH") || up.contains("CONFIG") {
                println!("  {name} -> {:?}", h);
            }
        }
    }

    println!("\n=== 含 CONFIG 的 Unknown 对象 ===");
    for (h, obj) in &doc.objects {
        if let acadrust::objects::ObjectType::Unknown { type_name, raw_dwg_data, raw_dwg_handle_bits, .. } = obj {
            if type_name.to_ascii_uppercase().contains("CONFIG") {
                let len = raw_dwg_data.as_ref().map_or(0, |d| d.len());
                println!("{type_name} handle={h:?} raw_dwg_data={len} bytes, handle_bits={raw_dwg_handle_bits}");
                if let Some(d) = raw_dwg_data {
                    println!("  head: {:02x?}", &d[..d.len().min(48)]);
                    let pat = 100.0f64.to_le_bytes();
                    let mut found = false;
                    for i in 0..d.len().saturating_sub(7) {
                        if &d[i..i + 8] == &pat[..] {
                            println!("  double 100.0 @ offset {i} (0x{i:x})");
                            found = true;
                        }
                    }
                    if !found {
                        println!("  （未找到 double 100.0）");
                    }
                }
            }
        }
    }
}
