//! 诊断：读 SHX 字体的 above/below/units_per_height，对比主字体和大字体。
use std::env;
use std::fs;

fn main() {
    for p in env::args().skip(1) {
        let bytes = fs::read(&p).unwrap();
        match cadcraft_fonts::shx::ShxFont::parse(&bytes) {
            Ok(f) => println!(
                "{} name={:?} kind={:?} above={} below={} units_per_height={}",
                p.split(['/', '\\']).last().unwrap(),
                f.name(),
                f.kind(),
                f.above(),
                f.below(),
                f.units_per_height()
            ),
            Err(e) => println!("{} 解析失败: {:?}", p, e),
        }
    }
}
