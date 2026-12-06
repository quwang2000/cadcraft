use std::env; use std::fs; use std::path::PathBuf;
use std::io::Cursor;
use acadrust::entities::EntityType;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let mut cnt = 0;
    for e in outcome.document.entities() {
        if let EntityType::Viewport(v) = &e {
            cnt += 1;
            println!("Viewport {:X}: paper中心=({:.0},{:.0}) 尺寸={:.0}x{:.0} view_center=({:.0},{:.0}) view_height={:.0} twist={:.3}",
                v.common.handle.value(), v.center.x, v.center.y, v.width, v.height,
                v.view_center.x, v.view_center.y, v.view_height, v.twist_angle);
        }
    }
    println!("Viewport 总数={}", cnt);
}
