use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_text_stream};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n=0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 1 { break; }
        if let Some(t) = extract_text_stream(&e.raw_data, e.handle_bits) {
            let total = (t.len() as i64) * 8;
            println!("text流 {} 字节 = {} bits", t.len(), total);
            let mut br = DwgBitReader::new(t.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            let mut idx = 0;
            while br.position_in_bits() < total {
                let before = br.position_in_bits();
                let s = br.read_variable_text();
                let after = br.position_in_bits();
                if after <= before { break; }
                println!("  str[{}] @ {}..{} ({}bits) = {:?}", idx, before, after, after-before, s);
                idx += 1;
            }
            println!("--- 剩余 bits @{}..{} = {} bits ---", br.position_in_bits(), total, total - br.position_in_bits());
        }
        n += 1;
    }
}
