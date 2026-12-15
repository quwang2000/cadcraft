use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, decrypt_str_auto};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in ta.iter().filter(|e| e.dxf_class == "TCH_MTEXT").take(4) {
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let _ver = br.read_byte();
        let _d08 = br.read_bit_double();
        let _d10 = br.read_bit_double();
        let _ver_text = br.read_byte();
        let _flag = br.read_byte();
        let base = br.position_in_bits();
        for off in 0..160 {
            br.set_position_in_bits(base + off);
            let v = br.read_byte();
            if v != 20 { continue; }
            let sid = br.read_handle(); // 样式ID（readHardPointerId vtable 0x88）
            let _content = br.read_variable_text(); // 内容（readString 明文）
            let a = br.read_bit_double(); // 位置点 Y
            let b = br.read_bit_double(); // Z
            let c = br.read_bit_double(); // X
            // 字高 = readString（main 流 BS 长度 + UTF-16 密文）
            let s = br.read_variable_text();
            let h = decrypt_str_auto(&s).map(|p| String::from_utf8_lossy(&p).into_owned()).unwrap_or_default();
            // 旋转 = 下一个 readString
            let s2 = br.read_variable_text();
            let r = decrypt_str_auto(&s2).map(|p| String::from_utf8_lossy(&p).into_owned()).unwrap_or_default();
            println!("{:X} 位置=({:.1},{:.1},{:.1}) 字高密文={:?}→{:?} 旋转密文={:?}→{:?}",
                e.handle, c, a, b,
                s.chars().take(8).collect::<String>(), h,
                s2.chars().take(8).collect::<String>(), r);
            break;
        }
    }
}
