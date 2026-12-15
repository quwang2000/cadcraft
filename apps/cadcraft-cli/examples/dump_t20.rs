use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.handle != 0x3AAC9 && e.handle != 0x3AAD5 && e.handle != 0x3AADC { continue; }
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits).unwrap();
        // read_entity_base 内部会精确解析字段容器（含 T20d1/d2/d4 的 main 流值），
        // 但字段值没暴露。这里手动按 main 流读：type_code + 版本 + 固定double + 软指针 + 字段容器。
        // 直接复用 reader 的 main 位位置：先 read_entity_base 推进到字段容器后。
        let _eb = r.read_entity_base();
        println!("{:X}: 字段容器解析后 main 位={}", e.handle, r.main.position_in_bits());
    }
}
