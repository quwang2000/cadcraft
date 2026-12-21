use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader, extract_column_poly_v8};

// A 验证：from_raw 改后(version=13/fv=20) 墙/柱读取无回归。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let (mut walls, mut cols) = (0, 0);
    for e in &ta {
        match e.dxf_class.as_str() {
            "TCH_WALL" if walls < 3 => {
                walls += 1;
                if let Some(mut r) = TianzhengReader::from_raw(&e.raw_data, e.handle_bits) {
                    if let Some(w) = r.read_tdb_wall() {
                        println!("WALL {:X}: v={} fv={} segments={} first={:?}",
                            e.handle, r.version, r.field_version, w.segments.len(),
                            w.segments.first().map(|s| (s.0, s.1, s.2, s.3)));
                    }
                }
            }
            "TCH_COLUMN" if cols < 3 => {
                cols += 1;
                let poly = extract_column_poly_v8(&e.raw_data, e.handle_bits);
                println!("COLUMN {:X}: poly_verts={}", e.handle, poly.map(|p| p.len()).unwrap_or(0));
            }
            _ => {}
        }
    }
}
