use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let class = env::args().nth(2).unwrap_or_else(|| "TCH_TEXT".to_string());
    let n: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let start: i64 = env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(130);
    let end: i64 = env::args().nth(5).and_then(|s| s.parse().ok()).unwrap_or(230);
    let mut c = 0;
    for e in &ta {
        if e.dxf_class != class { continue; }
        if c >= n { break; }
        c += 1;
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        println!("=== {} {:X} bit[{start}..{end}) ===", class, e.handle);
        let mut s = String::new();
        for i in start..end {
            br.set_position_in_bits(i);
            s.push(if br.read_bit() { '1' } else { '0' });
            if (i - start + 1) % 8 == 0 { s.push(' '); }
        }
        println!("{s}");
        // 也按字节打印（从 start 对齐的字节）
        let byte_start = (start / 8) as usize;
        let byte_end = ((end + 7) / 8) as usize;
        let hexs: Vec<String> = e.raw_data[byte_start..byte_end.min(e.raw_data.len())].iter().map(|x| format!("{:02x}", x)).collect();
        println!("bytes[{byte_start}..{byte_end}]: {}", hexs.join(" "));
    }
}
