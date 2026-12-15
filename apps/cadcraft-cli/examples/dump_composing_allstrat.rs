//! 对每个 byte∈5..=30 候选，用 6 种策略读位置点，报告哪种给出「X/Y 都是几百米内真实坐标」。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn plausible(x: f64, y: f64) -> bool {
    x.is_finite() && y.is_finite() && x.abs() > 500.0 && y.abs() > 500.0 && x.abs() < 1e7 && y.abs() < 1e7
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_COMPOSING") {
            continue;
        }
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let _tc = br.read_object_type();
        let _ve = br.read_byte();
        let _d08 = br.read_bit_double();
        let _d10 = br.read_bit_double();
        let _vt = br.read_byte();
        let _fl = br.read_byte();
        let base = br.position_in_bits();
        println!("=== h={:X} base={} ===", e.handle, base);
        for off in 0..512 {
            br.set_position_in_bits(base + off);
            let b = br.read_byte();
            if !(5..=30).contains(&b) {
                continue;
            }
            // 策略1/2: BD 三读
            br.set_position_in_bits(base + off + 8);
            let a = br.read_bit_double();
            let bb = br.read_bit_double();
            let c = br.read_bit_double();
            // 策略5/6: raw 三读（不跳2bit）
            br.set_position_in_bits(base + off + 8);
            let ra = br.read_raw_double();
            let rb = br.read_raw_double();
            let rc = br.read_raw_double();
            // 策略3/4: 跳2bit后 raw 三读
            br.set_position_in_bits(base + off + 8 + 2);
            let sa = br.read_raw_double();
            let sb = br.read_raw_double();
            let sc = br.read_raw_double();
            let mut hits = vec![];
            if plausible(a, bb) { hits.push(format!("BD-direct(a,b)=({:.1},{:.1})", a, bb)); }
            if plausible(c, a) { hits.push(format!("BD-reorder(c,a)=({:.1},{:.1})", c, a)); }
            if plausible(ra, rb) { hits.push(format!("RAW-direct(ra,rb)=({:.1},{:.1})", ra, rb)); }
            if plausible(rc, ra) { hits.push(format!("RAW-reorder(rc,ra)=({:.1},{:.1})", rc, ra)); }
            if plausible(sa, sb) { hits.push(format!("SKIP2-direct(sa,sb)=({:.1},{:.1})", sa, sb)); }
            if plausible(sc, sa) { hits.push(format!("SKIP2-reorder(sc,sa)=({:.1},{:.1})", sc, sa)); }
            if !hits.is_empty() {
                println!("  off={} byte={}: {}", off, b, hits.join(" | "));
            }
        }
    }
}
