use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // 第一个位置点 (110890.36, 17554.10) 的 readPoint3d 在字节148 bit_shift6
    // 试几个候选 bit offset
    let candidates = [1190i64, 1186, 1178, 1182];
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        for &off in &candidates {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(off);
            let mut abc = [0.0f64; 3];
            let mut ok = true;
            for k in 0..3 {
                let tag = br.read_raw_char();
                abc[k] = match tag { 0 => 0.0, 1 => 1.0, 0x40 => 1.0, t if t >= 0x80 => 0.0, _ => br.read_raw_double() };
                if !abc[k].is_finite() { ok = false; break; }
            }
            if !ok { continue; }
            // 重排 (A,B,C)=(Y,Z,X) → (X,Y,Z)=(C,A,B)
            let x = abc[2]; let y = abc[0];
            if (x - 110890.36).abs() < 0.5 && (y - 17554.10).abs() < 0.5 {
                println!("{:X} off={} → ({:.1},{:.1},{:.1})", e.handle, off, x, y, abc[1]);
            }
        }
    }
    println!("done");
}
