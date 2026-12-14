use std::env; use std::fs; use std::path::PathBuf; use std::io::Cursor;
use acadrust::DwgReader;

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let outcome = acadrust::DwgReader::from_stream_with_options(
        Cursor::new(bytes), acadrust::DwgReadOptions::failsafe(),
    ).read_with_stats().unwrap();
    for e in outcome.document.entities() {
        let (h, kind, name) = match e {
            acadrust::entities::EntityType::Unknown(u) => {
                (u.common.handle.value(), format!("Unknown"), u.dxf_name.clone())
            }
            acadrust::entities::EntityType::Extended(x) => {
                let sub = match &x.data {
                    acadrust::entities::ExtendedEntityData::Proxy(p) => p.dxf_subclass.clone(),
                    _ => "non-proxy".to_string(),
                };
                (x.common.handle.value(), format!("Extended({sub})"), "".to_string())
            }
            other => {
                // 其他类型（普通实体）
                (0, format!("{:?}", std::mem::discriminant(other)).chars().take(30).collect(), "".to_string())
            }
        };
        // 只打印 handle 0x3AAC9 或前几个 MTEXT/TEXT 相关
        if h == 0x3AAC9 || name.contains("MTEXT") || name.contains("TEXT") {
            println!("handle={:X} kind={} name={}", h, kind, name);
        }
    }
}
