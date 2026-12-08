use std::env;
use std::fs;

fn main() {
    for p in env::args().skip(1) {
        let bytes = fs::read(&p).unwrap();
        match cadcraft_fonts::shx::ShxFont::parse(&bytes) {
            Ok(f) => println!(
                "{} name={:?} above={} below={} units_per_height={}",
                p.rsplit('/').next().unwrap(),
                f.name(),
                f.above(),
                f.below(),
                f.units_per_height()
            ),
            Err(e) => println!("{} err={:?}", p, e),
        }
    }
}
