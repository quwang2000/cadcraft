use std::env; use std::fs; use std::path::PathBuf;
use std::io::Cursor;
use acadrust::entities::EntityType;
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(Cursor::new(bytes), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let (x0, x1) = (-254614.0, -170622.0);
    let mut cnt = 0;
    for e in outcome.document.entities() {
        if let EntityType::MText(m) = &e {
            let x = m.insertion_point.x;
            if x >= x0 && x <= x1 {
                cnt += 1;
                if cnt <= 10 {
                    let v = m.value.replace('\n', "\n").chars().take(30).collect::<String>();
                    println!("MText handle={:X} 插入点=({:.0},{:.0}) 字高={:.1} 内容={}", m.common.handle.value(), x, m.insertion_point.y, m.height, v);
                }
            }
        }
    }
    println!("图01 范围内普通 MText 数量={}", cnt);
}
