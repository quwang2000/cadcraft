//! 诊断：dump type 38 图元的完整 payload 布局，找对齐码 offset。
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut shown = 0;
    for e in &ta {
        if e.dxf_class != "cn:TDbText" && e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_AXIS_LABEL" && e.dxf_class != "cn:TDbAxisLabelSet" {
            continue;
        }
        // 用 acadrust 解 graphic_data 的 type 38 record
        if let Some(g) = acadrust::entities::ProxyGraphics::decode(&e.graphic_data) {
            for r in &g.records {
                if let acadrust::entities::ProxyGraphicRecord::Unknown { record_type: 38, data } = r {
                    println!("=== {} h={:X} type38 len={} ===", e.dxf_class, e.handle, data.len());
                    // offset 0-72 的 9 个 f64
                    let f: Vec<f64> = (0..72).step_by(8).map(|o| f64::from_le_bytes(data[o..o+8].try_into().unwrap())).collect();
                    println!("  f64[0..9] = {:?}", f);
                    // offset 72 起的 UTF-16 文字
                    let mut i = 72;
                    let mut txt = String::new();
                    while i + 1 < data.len() {
                        let u = u16::from_le_bytes([data[i], data[i+1]]);
                        i += 2;
                        if u == 0 { break; }
                        txt.push(char::from_u32(u as u32).unwrap_or('?'));
                    }
                    println!("  文字={:?} 结束于 offset {}", txt, i);
                    // 文字后的 u32 序列（char_count 对齐 + 后续）
                    let mut j = (i + 3) & !3;
                    let u32s: Vec<u32> = (0..8).map(|k| u32::from_le_bytes(data[j+k*4..j+k*4+4].try_into().unwrap())).collect();
                    println!("  u32[0..8] @{} = {:?}", j, u32s);
                    // 后续 f64（height/width_factor）
                    let mut p = j + 32;
                    let mut vals = Vec::new();
                    while p + 8 <= data.len() && vals.len() < 6 {
                        vals.push(f64::from_le_bytes(data[p..p+8].try_into().unwrap()));
                        p += 8;
                    }
                    println!("  f64@{} = {:?}", j + 32, vals);
                    shown += 1;
                    if shown >= 5 { return; }
                }
            }
        }
    }
}
