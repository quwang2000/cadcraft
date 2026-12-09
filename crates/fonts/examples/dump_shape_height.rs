use std::fs;
fn main() {
    let main = cadcraft_fonts::shx::ShxFont::parse(&fs::read("C:/Tangent/TArchT30V1/SYS/gbenor.shx").unwrap()).unwrap();
    let big = cadcraft_fonts::shx::ShxFont::parse(&fs::read("E:/my soft/CADCraft/Fonts/gbcbig.shx").unwrap()).unwrap();
    println!("gbenor above={} uph={}", main.above(), main.units_per_height());
    println!("gbcbig above={} uph={} (修复后应为字形高~7.85)", big.above(), big.units_per_height());
    let font = cadcraft_fonts::TextFont::Shx(std::sync::Arc::new(
        cadcraft_fonts::shx::ShxText::new(Some(std::sync::Arc::new(main)), Some(std::sync::Arc::new(big)), "gbcbig", false)));
    for s in ["中", "A", "a", "金属附框"] {
        let sh = cadcraft_fonts::shape_line(&font, s, 100.0, 1.0, 0.0);
        let (mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY);
        for st in &sh.strokes { for p in st { y0 = y0.min(p.y); y1 = y1.max(p.y); } }
        println!("  {:?} 视觉高度 = {:.1} (h=100)", s, y1 - y0);
    }
}
