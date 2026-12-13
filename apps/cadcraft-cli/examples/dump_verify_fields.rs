//! 验证三个新字段表方法 read_tdb_sheet/read_tdb_dimension/read_tdb_axis_label。
//! 用法：cargo run -p cadcraft-cli --example dump_verify_fields -- "<图纸.dwg>"
use std::env;
use std::path::PathBuf;

use craft_dwg::tianzheng::{read_tianzheng, TianzhengReader};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut n_sheet = 0;
    let mut n_dim = 0;
    let mut n_axis = 0;
    for e in &ta {
        let c = e.dxf_class.to_ascii_uppercase();
        let mut r = TianzhengReader::from_raw(&e.raw_data, e.handle_bits);
        if c.contains("SHEET") {
            if let Some(f) = r.as_mut().and_then(|r| r.read_tdb_sheet()) {
                println!("SHEET {:X} pos=({:.0},{:.0},{:.0}) 行高数={} 列宽数={} 单元格数={}",
                    e.handle, f.position.0, f.position.1, f.position.2,
                    f.row_heights.len(), f.column_widths.len(), f.cells.len());
                println!("  行高前6: {:?}", f.row_heights.iter().take(6).collect::<Vec<_>>());
                println!("  单元格前6: {:?}", f.cells.iter().take(6).collect::<Vec<_>>());
            }
            n_sheet += 1;
        } else if c.contains("DIMENSION") {
            if let Some(f) = r.as_mut().and_then(|r| r.read_tdb_dimension()) {
                if n_dim < 5 {
                    println!("DIM {:X} pos=({:.1},{:.1},{:.1}) 尺寸值={:.4} 样式={:X}",
                        e.handle, f.position.0, f.position.1, f.position.2, f.dim_value, f.style_id);
                }
            }
            n_dim += 1;
        } else if c.contains("AXIS") && c.contains("LABEL") {
            if let Some(f) = r.as_mut().and_then(|r| r.read_tdb_axis_label()) {
                println!("AXIS {:X} start=({:.1},{:.1}) end=({:.1},{:.1}) labels={:?}",
                    e.handle, f.start.0, f.start.1, f.end.0, f.end.1, f.labels);
            }
            n_axis += 1;
        }
    }
    println!("共 sheet={n_sheet} dim={n_dim} axis={n_axis}");
}
