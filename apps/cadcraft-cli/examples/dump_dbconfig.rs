use std::env; use std::path::PathBuf;
use acadrust::objects::ObjectType;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let o = acadrust::DwgReader::from_stream_with_options(std::io::Cursor::new(&b), acadrust::DwgReadOptions::failsafe()).read_with_stats().ok();
    if let Some(o) = o {
        for (k, obj) in &o.document.objects {
            if let ObjectType::Unknown { type_name, raw_dwg_data: Some(d), .. } = obj {
                if type_name == "TCH_DBCONFIG" {
                    println!("TCH_DBCONFIG raw {}B", d.len());
                    for off in (0..d.len().saturating_sub(8)).step_by(8) {
                        let v = f64::from_le_bytes(d[off..off+8].try_into().unwrap());
                        if v.is_finite() && v.abs() > 1.0 && v.abs() < 1e5 {
                            println!("  +0x{:03x} = {:.3}", off, v);
                        }
                    }
                }
            }
        }
    }
}
