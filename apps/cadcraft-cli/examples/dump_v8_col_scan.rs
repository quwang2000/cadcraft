use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

// dump 指定 handle 柱子的 raw_data 里 raw double 序列（找 >1000 的坐标值），对比 OK vs 丢。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let target = env::args().nth(2).unwrap_or_else(|| "5EC".to_string());
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" { continue; }
        if format!("{:X}", e.handle) != target { continue; }
        let raw = &e.raw_data;
        let total = (raw.len() as i64) * 8 - e.handle_bits;
        println!("=== COLUMN {} raw {}B handle_bits {} ===", target, raw.len(), e.handle_bits);
        let raw_at = |bit: i64| -> f64 {
            let mut r = DwgBitReader::new(raw.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
            r.set_position_in_bits(bit);
            r.read_raw_double()
        };
        // dump bit 0..2000 里 raw double（64bit 步长），打印绝对值 >1000 的坐标
        let mut shown = 0;
        for i in (0..total.min(3000)).step_by(64) {
            let v = raw_at(i);
            if v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7 {
                println!("  bit {}: {:.1}", i, v);
                shown += 1;
                if shown >= 20 { break; }
            }
        }
        if shown == 0 { println!("  (bit0..3000 无 >1000 的 raw double)"); }
    }
}
