//! 诊断：dump 指定 handle 的符号类实体 main 流的 raw + BD double 序列（找顶点/基点）。
//! 用法：cargo run -p cadcraft-cli --example dump_symb_stream -- <图纸.dwg> <handle_hex>
use std::env;
use std::path::PathBuf;

use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
use craft_dwg::tianzheng::read_tianzheng;

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let want = env::args().nth(2).expect("handle 十六进制");
    let want = u64::from_str_radix(want.trim_start_matches("0x"), 16).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if e.handle != want {
            continue;
        }
        println!("=== {} h={:X} raw={}B handle_bits={} ===", e.dxf_class, e.handle, e.raw_data.len(), e.handle_bits);
        let raw = &e.raw_data;
        let total_bits = (raw.len() as i64) * 8 - e.handle_bits;
        let mut br = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let base = br.position_in_bits();
        println!("type_code 后 base={} bit (byte {})", base, base / 8);

        let mut raw_hits: Vec<(i64, f64)> = Vec::new();
        let mut bd_hits: Vec<(i64, f64)> = Vec::new();
        for off in 0..total_bits.saturating_sub(base) {
            br.set_position_in_bits(base + off);
            let v = br.read_raw_double();
            if v.is_finite() && v.abs() > 500.0 && v.abs() < 1e7 {
                raw_hits.push((off, v));
            }
            br.set_position_in_bits(base + off);
            let b = br.read_bit_double();
            if b.is_finite() && b.abs() > 500.0 && b.abs() < 1e7 {
                bd_hits.push((off, b));
            }
        }
        fn dedup(hits: Vec<(i64, f64)>) -> Vec<(i64, f64)> {
            let mut last = -100i64;
            let mut out = Vec::new();
            for (off, v) in hits {
                if off - last < 60 { continue; }
                last = off;
                out.push((off, v));
            }
            out
        }
        let raw_out = dedup(raw_hits);
        let bd_out = dedup(bd_hits);
        println!("raw double 候选（>500 且 <1e7）{} 个：", raw_out.len());
        for (off, v) in raw_out {
            println!("  raw bit={} (byte {:.2}): {:.4}", off, off as f64 / 8.0, v);
        }
        println!("BD double 候选（>500 且 <1e7）{} 个：", bd_out.len());
        for (off, v) in bd_out {
            println!("  BD  bit={} (byte {:.2}): {:.4}", off, off as f64 / 8.0, v);
        }
    }
}
