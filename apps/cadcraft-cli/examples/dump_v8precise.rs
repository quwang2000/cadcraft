//! 验证 V8 墙几何精确读（read_tdb_wall V8 分支 + extract_wall_segments_v8 精确路径）。
//! 打印每个 TCH_WALL 的 segments（建筑坐标 mm），对比 Frida 实测值。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" {
            continue;
        }
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits).unwrap();
        let wall = r.read_tdb_wall();
        println!(
            "=== WALL {:X} version={} segments={} ===",
            e.handle,
            r.version,
            wall.as_ref().map(|w| w.segments.len()).unwrap_or(0)
        );
        if let Some(w) = wall {
            for (i, s) in w.segments.iter().enumerate() {
                println!(
                    "  seg[{}] ({:.2},{:.2},{:.2}) -> ({:.2},{:.2},{:.2})",
                    i, s.0, s.1, s.2, s.3, s.4, s.5
                );
            }
        }
        n += 1;
        if n >= 4 {
            break;
        }
    }
}
