use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_column_poly_v8};
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

// 诊断柱子丢失：内联 extract_column_poly_v8 逻辑，统计丢的数量和原因（顶点数不足 vs 半宽超范围）。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let (mut total, mut ok, mut lost) = (0, 0, 0);
    for e in &ta {
        if e.dxf_class != "TCH_COLUMN" { continue; }
        total += 1;
        match extract_column_poly_v8(&e.raw_data, e.handle_bits) {
            Some(_) => { ok += 1; }
            None => {
                lost += 1;
                let d = diag(&e.raw_data, e.handle_bits);
                println!("COLUMN {:X}: 丢 — {}", e.handle, d);
            }
        }
    }
    println!("=== 总计 {} OK {} 丢 {}", total, ok, lost);
}

fn diag(raw_data: &[u8], handle_bits: i64) -> String {
    let total_bits = (raw_data.len() as i64) * 8 - handle_bits;
    let flag_pos = total_bits - 1;
    let mut br = DwgBitReader::new(raw_data.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
    br.set_position_in_bits(flag_pos);
    if !br.read_bit() { return "flag=0".to_string(); }
    let mut length = flag_pos - 16;
    br.set_position_in_bits(length);
    let mut str_size = br.read_raw_ushort() as i64;
    if str_size & 0x8000 != 0 {
        length -= 16;
        br.set_position_in_bits(length);
        str_size &= 0x7fff;
        str_size += ((br.read_raw_ushort() as i64) & 0xffff) << 15;
    }
    let text_start = length - str_size;
    if text_start <= 0 { return "text_start<=0".to_string(); }
    let raw_at = |bit: i64| -> f64 {
        let mut r = DwgBitReader::new(raw_data.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        r.set_position_in_bits(bit);
        r.read_raw_double()
    };
    let coord = |v: f64| v.is_finite() && v.abs() > 1000.0 && v.abs() < 1e7;
    let zero = |v: f64| v.is_finite() && v.abs() < 100.0;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut i = 0i64;
    while i < text_start - 192 {
        let x = raw_at(i);
        let y = raw_at(i + 64);
        let z = raw_at(i + 128);
        if coord(x) && coord(y) && zero(z) {
            pts.push((x, y));
            i += 192;
        } else {
            i += 1;
        }
    }
    if pts.len() < 2 {
        return format!("顶点不足({})", pts.len());
    }
    let minx = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let maxx = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let miny = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let maxy = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let hw = (maxx - minx) / 2.0;
    let hh = (maxy - miny) / 2.0;
    format!("顶点{}个 半宽=({:.0}x{:.0})", pts.len(), hw, hh)
}
