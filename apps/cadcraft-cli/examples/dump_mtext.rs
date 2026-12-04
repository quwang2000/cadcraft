//! dump cn:TDbMText 多行文字：main 流完整解析 + text 流。
//! 用法：cargo run -p cadcraft-cli --example dump_mtext -- <图纸.dwg> [类名筛选]
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{extract_text_stream, parse_text_strings, parse_tianzheng_fields_v9, read_tianzheng};

fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        let t: String = s.chars().take(n).collect();
        format!("{t}…")
    } else {
        s.to_string()
    }
}

fn dump_main(raw_data: &[u8]) {
    use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
    use acadrust::io::dwg::DwgVersion;
    use acadrust::types::DxfVersion;
    let mut br = DwgBitReader::new(raw_data.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
    let count = br.read_bit_long();
    println!("  字段数(BL) = {} @{}", count, br.position_in_bits());
    for i in 0..count.min(40) {
        let before = br.position_in_bits();
        let ty = br.read_raw_char();
        match ty {
            0 => println!("    [{i}] @{before} 类型0 bool = {}", br.read_bit()),
            1 | 2 => println!("    [{i}] @{before} 类型{ty} char = {}", br.read_raw_char()),
            3 => println!("    [{i}] @{before} 类型3 byte = {}", br.read_raw_char()),
            4 => println!("    [{i}] @{before} 类型4 uint16 = {}", br.read_bit_short()),
            5 => println!("    [{i}] @{before} 类型5 int16 = {}", br.read_bit_short()),
            6 => println!("    [{i}] @{before} 类型6 int32 = {}", br.read_bit_long()),
            200..=210 => println!("    [{i}] @{before} 类型{ty} double = {:.6}", br.read_bit_double()),
            _ => println!("    [{i}] @{before} 类型{ty} (default，不写值)"),
        }
    }
    println!("  字段容器后 @{}", br.position_in_bits());
}

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let filter: Vec<String> = args.collect();
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut shown = 0usize;
    for e in &ta {
        if !filter.is_empty() && !filter.iter().any(|c| e.dxf_class.contains(c)) {
            continue;
        }
        if shown >= 2 {
            break;
        }
        shown += 1;
        println!("\n===== {} handle={:X} raw={}B handle_bits={} =====",
            e.dxf_class, e.handle, e.raw_data.len(), e.handle_bits);
        // raw_data 按 f64 扫描，找非 0/1 的值（坐标/缩放/旋转）
        println!("  --- raw f64 非 0/1 值 ---");
        for o in (0..e.raw_data.len() / 8).map(|i| i * 8) {
            let v = f64::from_le_bytes(e.raw_data[o..o + 8].try_into().unwrap());
            if v != 0.0 && v != 1.0 && v.is_finite() {
                println!("    @{o:>5}: {v:.6}");
            }
        }
        println!("  --- main 流 ---");
        dump_main(&e.raw_data);
        println!("  --- text 流 ---");
        if let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let strings = parse_text_strings(&text);
            println!("  text 流 {} 串:", strings.len());
            for (i, s) in strings.iter().enumerate() {
                println!("    [{i}] {:?}", short(s, 80));
            }
        }
        if let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) {
            println!("  --- fields: guid={} fixed({})={:?} named({}) tail({}) ---",
                short(&f.guid, 20), f.fixed_fields.len(),
                f.fixed_fields.iter().map(|s| short(s, 14)).collect::<Vec<_>>(),
                f.named_fields.len(), f.tail_fields.len());
            for (n, v) in &f.named_fields {
                println!("    {n} = {v}");
            }
        }
    }
}
