use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream, parse_text_strings, decrypt_field_v9, parse_tianzheng_fields_v9};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_OPENING" { continue; }
        if n >= 5 { break; }
        let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits).unwrap();
        // named_fields 含类型（门窗用途→普通窗/门）
        let ty: Vec<String> = f.named_fields.iter().filter(|(n,v)| n.contains("用途")||v.contains("门")||v.contains("窗")).map(|(n,v)| format!("{}={}", n, v)).collect();
        // 旋转角 = tail[4]（字符串[16]=π）
        let rot = f.tail_fields.get(4).and_then(|s| s.parse::<f64>().ok());
        println!("OPENING {:X}: 类型={:?} 旋转tail[4]={:?} 宽tail[1]={:?}", e.handle, ty, rot, f.tail_fields.get(1));
        n += 1;
    }
}
