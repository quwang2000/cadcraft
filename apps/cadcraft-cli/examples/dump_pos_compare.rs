use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_position_v9, TianzhengReader};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut ntext = 0; let mut ndim = 0; let mut nelev = 0;
    for e in &ta {
        match e.dxf_class.as_str() {
            "TCH_TEXT" | "TCH_MTEXT" => {
                if ntext >= 12 { continue; }
                let pos_v9 = extract_position_v9(&e.raw_data);
                let full = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                    .as_mut().and_then(|r| r.read_tdb_text(&e.dxf_class));
                let pos = full.as_ref().map(|f| f.position).unwrap_or((0.0,0.0,0.0));
                let txt = full.as_ref().map(|f| f.content.chars().take(12).collect::<String>()).unwrap_or_default();
                println!("{} {:X} pos_v9={:?} rd_pos=({:.1},{:.1}) txt={:?}", e.dxf_class, e.handle, pos_v9, pos.0, pos.1, txt);
                ntext += 1;
            }
            "TCH_DIMENSION2" => {
                if ndim >= 15 { continue; }
                let pos_v9 = extract_position_v9(&e.raw_data);
                let full = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                    .as_mut().and_then(|r| r.read_tdb_dimension2());
                let pos = full.as_ref().map(|f| f.position).unwrap_or((0.0,0.0,0.0));
                let dv = full.as_ref().map(|f| (f.dim_value1, f.dim_value2)).unwrap_or((0.0,0.0));
                println!("TCH_DIMENSION2 {:X} pos_v9={:?} rd_pos=({:.1},{:.1}) dim=({:.1},{:.1})", e.handle, pos_v9, pos.0, pos.1, dv.0, dv.1);
                ndim += 1;
            }
            "TCH_ELEVATION" => {
                if nelev >= 10 { continue; }
                let full = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                    .as_mut().and_then(|r| r.read_tdb_symb_elevation());
                let v = full.as_ref().map(|f| f.vertex).unwrap_or((0.0,0.0));
                let txt = full.as_ref().map(|f| f.text.chars().take(12).collect::<String>()).unwrap_or_default();
                let h = full.as_ref().map(|f| f.height).unwrap_or(0.0);
                println!("TCH_ELEVATION {:X} vertex=({:.1},{:.1}) h={:.2} txt={:?}", e.handle, v.0, v.1, h, txt);
                nelev += 1;
            }
            _ => {}
        }
    }
    eprintln!("text={} dim={} elev={}", ntext, ndim, nelev);
}
