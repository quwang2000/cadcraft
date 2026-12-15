//! 对 byte=16 候选，用多种策略读位置点：BD(double) 与 raw double，直读 vs (Y,Z,X) 重排。
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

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
            // BD 三读
            let a = br.read_bit_double();
            let bb = br.read_bit_double();
            let c = br.read_bit_double();
            // raw 三读（从 byte 之后重新定位）
            br.set_position_in_bits(base + off + 8);
            let ra = br.read_raw_double();
            let rb = br.read_raw_double();
            let rc = br.read_raw_double();
            println!(
                "  off={} byte={} | BD(a,b,c)=({:.2},{:.2},{:.2}) BD_reorder(c,a,b)=({:.2},{:.2},{:.2}) | RAW(a,b,c)=({:.2},{:.2},{:.2}) RAW_reorder(c,a,b)=({:.2},{:.2},{:.2})",
                off, b, a, bb, c, c, a, bb, ra, rb, rc, rc, ra, rb
            );
        }
    }
}
