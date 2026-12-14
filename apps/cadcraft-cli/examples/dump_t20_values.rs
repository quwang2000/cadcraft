use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.handle != 0x3AAC9 && e.handle != 0x3AAD5 && e.handle != 0x3AADC { continue; }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.read_object_type();
        let ver = br.read_byte();
        let d08 = br.read_bit_double();
        let d10 = br.read_bit_double();
        // 软指针列表（main 流）
        let flag = br.read_byte();
        if flag & 1 != 0 { let c = br.read_byte() as usize; for _ in 0..c { br.read_handle(); } }
        if flag & 2 != 0 { let c = br.read_byte() as usize; for _ in 0..c { br.read_handle(); } }
        // 字段容器：readInt32 字段数 + 每字段 [readInt16 类型 + case 值]
        let count = br.read_bit_long();
        let mut vals = Vec::new();
        for _ in 0..count {
            let ty = br.read_bit_short();
            match ty {
                200 => { vals.push(br.read_bit_double()); }
                202 | 205 => { br.read_bit_double(); br.read_bit_double(); br.read_bit_double(); }
                _ => {}
            }
        }
        println!("{:X}: ver={} d08={:.4} d10={:.4} flag={:#x} 字段容器值={:?}",
            e.handle, ver, d08, d10, flag, vals);
    }
}
