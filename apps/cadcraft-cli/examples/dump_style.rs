use std::env; use std::fs; use std::path::PathBuf;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let r = acadrust::DwgReader::from_stream_with_options(std::io::Cursor::new(&b), acadrust::DwgReadOptions::failsafe()).read_with_stats().unwrap();
    let styles: Vec<_> = r.document.text_styles.iter().collect();
    println!("STYLE 表（前 12 个，共 {} 个）：", styles.len());
    for (i, st) in styles.iter().take(12).enumerate() {
        println!("  [{i}] name={:?} width_factor={:.3} fixed_height={:.3}", st.name, st.width_factor, st.height);
    }
}
