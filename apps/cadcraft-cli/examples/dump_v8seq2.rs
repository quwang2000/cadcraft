//! 从 bit 84 起顺序读墙字段（RAW filer 读：readPoint3d=3×BD、readDouble=BD、readInt32=bit_long），
//! 打印每个字段的值与 bit 位置，确定 version=2 墙的精确序列。
use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _ = br.read_object_type();
        let _ = br.read_byte(); // TEntityBase version
        let _ = br.read_bit_double(); // fixed_double1
        let p = br.position_in_bits();
        println!("=== WALL {:X} 墙版本 byte 位置 @{}bit ===", e.handle, p);
        let wv = br.read_byte();
        println!("  墙版本 = {}", wv);
        // 顺序读 12 个 BD double，标注位置
        for i in 0..12 {
            let pos = br.position_in_bits();
            let v = br.read_bit_double();
            println!("  BD[{:2}] @bit{} = {:.4}", i, pos, v);
        }
        n += 1;
        if n >= 2 { break; }
    }
}
