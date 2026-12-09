//! 诊断：dump DWG 的 OBJECTS 区对象（type_name 统计 + Unknown 对象详情），找天正全局设置对象。
//! 用法：cargo run -p cadcraft-cli --example dump_objects -- <图纸.dwg>
use std::env;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    println!("=== read_dbconfig_pscale = {:?} ===", cadcraft_dwg::tianzheng::read_dbconfig_pscale(&bytes));
    let outcome = acadrust::DwgReader::from_stream_with_options(
        Cursor::new(&bytes),
        acadrust::DwgReadOptions::failsafe(),
    )
    .read_with_stats()
    .unwrap();
    let doc = &outcome.document;
    println!("=== STYLE 表（name/height/font/big_font/_TCH XData）===");
    for style in doc.text_styles.iter() {
        let xdata = doc
            .object_xdata
            .get(&style.handle)
            .and_then(|xd| xd.get_record("_TCH"))
            .map(|rec| format!("{:?}", rec.values))
            .unwrap_or_default();
        println!(
            "  STYLE {} {:X} height={} font={:?} big={:?} _TCH={}",
            style.name, style.handle.value(), style.height, style.font_file, style.big_font_file, xdata
        );
    }

    // 1. 对象类型统计
    let mut stat: std::collections::BTreeMap<String, usize> = Default::default();
    for o in doc.objects.values() {
        let name = match o {
            acadrust::objects::ObjectType::Unknown { type_name, .. } => type_name.clone(),
            acadrust::objects::ObjectType::ProxyObject(p) => format!("Proxy({})", p.class_id),
            other => format!("{:?}", std::mem::discriminant(other)),
        };
        *stat.entry(name).or_default() += 1;
    }
    println!("=== OBJECTS 区对象类型统计（{} 个）===", doc.objects.len());
    for (k, v) in stat.iter() {
        println!("  {} : {}", k, v);
    }

    // 2. Unknown 对象的 raw_dwg_data 大小（天正自定义对象）
    println!("\n=== Unknown 对象（天正自定义对象）===");
    for o in doc.objects.values() {
        if let acadrust::objects::ObjectType::Unknown {
            handle,
            type_name,
            raw_dwg_data,
            raw_dwg_handle_bits,
            ..
        } = o
        {
            let sz = raw_dwg_data.as_ref().map(|d| d.len()).unwrap_or(0);
            println!("  {} {:X} raw={}B bits={:?}", type_name, handle.value(), sz, raw_dwg_handle_bits);
            // TCH_DBCONFIG：天正数据库配置（当前比例/当前层高等全局设置），dump raw hex+ASCII
            if type_name == "TCH_DBCONFIG" {
                if let Some(d) = raw_dwg_data {
                    for (i, chunk) in d.chunks(16).enumerate() {
                        let hex: Vec<String> = chunk.iter().map(|b| format!("{:02x}", b)).collect();
                        let ascii: String = chunk.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect();
                        println!("    {:04x}  {:48}  {}", i * 16, hex.join(" "), ascii);
                    }
                    // 逐字节偏移解析 float64，找 100.0（当前比例）/3000.0（当前层高）/36.0 等
                    println!("    --- float64 扫描（逐字节）---");
                    for off in 0..d.len().saturating_sub(8) {
                        let v = f64::from_le_bytes(d[off..off + 8].try_into().unwrap());
                        if (v - 100.0).abs() < 0.001 || (v - 3000.0).abs() < 1.0 || (v - 36.0).abs() < 0.001 || (v - 3.5).abs() < 0.001 || (v - 350.0).abs() < 0.5 || (v - 1.0).abs() < 1e-9 || (v - 0.5).abs() < 1e-9 {
                            println!("      off={:#06x} f64={}", off, v);
                        }
                    }
                }
            }
        }
    }
}
