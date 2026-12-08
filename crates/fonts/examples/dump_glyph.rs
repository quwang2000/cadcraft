use std::fs;

fn extent(g: &cadcraft_fonts::shx::ShxGlyph) -> (f64, f64, f64, f64) {
    let (mut minx, mut miny, mut maxx, mut maxy) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for st in &g.strokes {
        for p in st {
            minx = minx.min(p.x);
            miny = miny.min(p.y);
            maxx = maxx.max(p.x);
            maxy = maxy.max(p.y);
        }
    }
    (minx, miny, maxx, maxy)
}

fn main() {
    let tggj = cadcraft_fonts::shx::ShxFont::parse(&fs::read("C:/Tangent/TArchT30V1/SYS/TGGj.shx").unwrap()).unwrap();
    let hztxt = cadcraft_fonts::shx::ShxFont::parse(&fs::read("C:/Tangent/TArchT30V1/SYS/HZTXT.SHX").unwrap()).unwrap();
    println!("TGGj above={} HZTXT above={}", tggj.above(), hztxt.above());
    // 英文 'A'(0x41) 在 TGGj（unifont）
    for code in [0x41u16, 0x31u16, 0x61u16] {
        if let Some(g) = tggj.glyph(code, false) {
            let (_, miny, _, maxy) = extent(&g);
            println!("TGGj 字形0x{:X}: miny={:.0} maxy={:.0} 高={:.0}", code, miny, maxy, maxy - miny);
        }
    }
    // 中文在 HZTXT（bigfont），试几个 double-byte code
    for code in [0xA1A1u16, 0xA3A1u16, 0xB0A1u16, 0xD6D0u16, 0xCED1u16] {
        if let Some(g) = hztxt.glyph(code, false) {
            let (_, miny, _, maxy) = extent(&g);
            println!("HZTXT 字形0x{:X}: miny={:.0} maxy={:.0} 高={:.0}", code, miny, maxy, maxy - miny);
        }
    }
}
