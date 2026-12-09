use std::fs;

fn extent(g: &cadcraft_fonts::shx::ShxGlyph) -> (f64, f64) {
    let (mut miny, mut maxy) = (f64::INFINITY, f64::NEG_INFINITY);
    for st in &g.strokes {
        for p in st {
            miny = miny.min(p.y);
            maxy = maxy.max(p.y);
        }
    }
    (miny, maxy)
}

fn main() {
    for p in std::env::args().skip(1) {
        let f = cadcraft_fonts::shx::ShxFont::parse(&fs::read(&p).unwrap()).unwrap();
        println!(
            "{}  above={} below={} uph={}",
            p.rsplit('/').next().unwrap(),
            f.above(),
            f.below(),
            f.units_per_height()
        );
        // 英文 'A'(0x41) 和数字 '1'(0x31)
        for code in [0x41u16, 0x31u16, 0x61u16] {
            if let Some(g) = f.glyph(code, false) {
                let (miny, maxy) = extent(&g);
                println!("    0x{:X} miny={:.0} maxy={:.0} 高={:.0}  视觉/above={:.3}", code, miny, maxy, maxy - miny, (maxy - miny) / f.units_per_height());
            }
        }
        // 中文：0xD6D0=中, 0xB0A1=啊, 0xB8DF=高, 全角标点 0xA3A1=！, 0xA3AC=（
        for code in [0xD6D0u16, 0xB0A1u16, 0xB8DFu16, 0xA3A1u16, 0xA3ACu16] {
            if let Some(g) = f.glyph(code, false) {
                let (miny, maxy) = extent(&g);
                println!("    0x{:X} miny={:.0} maxy={:.0} 高={:.0}  视觉/above={:.3}", code, miny, maxy, maxy - miny, (maxy - miny) / f.units_per_height());
            } else {
                println!("    0x{:X} 无字形", code);
            }
        }
    }
}
