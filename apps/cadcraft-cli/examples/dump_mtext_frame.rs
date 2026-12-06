use std::env; use std::fs; use std::path::PathBuf;
use std::io::Cursor;
use acadrust::entities::EntityType;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let (x0, x1) = (-254614.0, -170622.0);
    let mut mtext = 0; let mut text = 0;
    for e in outcome.document.entities() {
        match &e {
            EntityType::MText(m) => {
                // MText 有 insert_point/location，判断 X
                let x = m.common.handle.value() as f64; // 占位，实际看 location
                mtext += 1;
            }
            EntityType::Text(t) => {
                text += 1;
            }
            _ => {}
        }
    }
    println!("MText 总数={} Text 总数={}", mtext, text);
}
