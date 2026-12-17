use std::env; use std::io::Cursor; use std::path::PathBuf;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let o = acadrust::DwgReader::from_stream_with_options(Cursor::new(b), acadrust::DwgReadOptions::failsafe())
        .read_with_stats().ok();
    if let Some(out) = o {
        let doc = &out.document;
        println!("extmin = {:?}", doc.header.model_space_extents_min);
        println!("extmax = {:?}", doc.header.model_space_extents_max);
    }
}
