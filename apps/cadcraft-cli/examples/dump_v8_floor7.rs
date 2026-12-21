use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 找散水 69D，扫描 main 流，找 Frida 实测顶点值 (43871, 33118) 附近
    for e in &ta {
        if e.dxf_class != "TCH_APRON" || e.handle != 0x69D { continue; }
        let total = (e.raw_data.len() as i64) * 8 - e.handle_bits;
        println!("APRON 69D main={}bit", total);
        let target = |v: f64| (v - 43871.11).abs() < 0.5 || (v - 33118.47).abs() < 0.5 || (v - 45071.11).abs() < 0.5;
        // 扫描 BD double，找目标值
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let mut i = 0i64;
        let mut hits = 0;
        while i < total - 64 && hits < 30 {
            br.set_position_in_bits(i);
            let v = br.read_bit_double();
            let l = br.position_in_bits() - i;
            if target(v) {
                println!("  BD @bit{i}: {v:.2} (消耗 {l}bit)");
                hits += 1;
                i += l;
            } else {
                i += 1;
            }
        }
        break;
    }
}
