//! dump TCH_SHEET（表）的 named 文字 + tail 坐标大数（÷2^39），理解单元格坐标配对。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_sheet -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_SHEET") { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue };
        println!("=== TCH_SHEET {:X} fixed={:?} ===", e.handle, f.fixed_fields);
        println!("named({}) 前 30:", f.named_fields.len());
        for (n, v) in f.named_fields.iter().take(30) {
            println!("    {:?} = {:?}", n.chars().take(30).collect::<String>(), v);
        }
        // tail 里的坐标大数（÷2^39），按顺序
        println!("tail({}) 坐标大数(÷2^39):", f.tail_fields.len());
        let mut idx = 0;
        for s in &f.tail_fields {
            if let Ok(v) = s.parse::<f64>() {
                if v.abs() > 1e14 {
                    println!("    tail[{idx}] = {:.1}mm ({:.2}m)", v / 549755813888.0, v / 549755813888.0 / 1000.0);
                }
            }
            idx += 1;
        }
        break;
    }
}
