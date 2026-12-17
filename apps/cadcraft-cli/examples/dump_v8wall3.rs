//! 用 TianzhengReader 正确顺序解析 V8 墙：read_entity_base 定位 → 读墙版本 byte → 读起点/终点 Point3d。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits).unwrap();
        println!("=== WALL {:X} version={} ===", e.handle, r.version);
        let eb = r.read_entity_base();
        println!("  read_entity_base: {:?} @bit{}", eb, r.main.position_in_bits());
        // 墙版本 byte（vtable 0x158）
        let wv = r.main.read_byte();
        println!("  墙版本byte = {} @bit{}", wv, r.main.position_in_bits());
        // 起点 (Y,Z,X)
        let y1 = r.main.read_bit_double();
        let z1 = r.main.read_bit_double();
        let x1 = r.main.read_bit_double();
        println!("  起点 (X,Y,Z)=({:.2}, {:.2}, {:.2}) @bit{}", x1, y1, z1, r.main.position_in_bits());
        // 终点
        let y2 = r.main.read_bit_double();
        let z2 = r.main.read_bit_double();
        let x2 = r.main.read_bit_double();
        println!("  终点 (X,Y,Z)=({:.2}, {:.2}, {:.2}) @bit{}", x2, y2, z2, r.main.position_in_bits());
        n += 1;
        if n >= 3 { break; }
    }
}
