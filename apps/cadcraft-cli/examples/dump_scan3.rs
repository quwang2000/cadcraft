use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let handle = env::args().nth(2).unwrap_or_default();
    let b = fs::read(&p).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    // Frida 实测位置点 (X,Y)
    let targets = [(110890.36f64, 17554.10), (112159.86, -446.05), (40645.72, -7379.81)];
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        if !handle.is_empty() && !format!("{:X}", e.handle).contains(&handle) { continue; }
        for off in 0..=2000 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(off);
            let mut abc = [0.0f64; 3];
            let mut ok = true;
            for k in 0..3 {
                let tag = br.read_raw_char();
                abc[k] = match tag { 0 => 0.0, 1 => 1.0, 0x40 => 1.0, t if t >= 0x80 => 0.0, _ => br.read_raw_double() };
                if !abc[k].is_finite() || abc[k].abs() > 5e7 { ok = false; break; }
            }
            if !ok { continue; }
            // 重排 (A,B,C)=(Y,Z,X) → (X,Y,Z)=(C,A,B)
            let x = abc[2]; let y = abc[0];
            for &(tx, ty) in &targets {
                if (x - tx).abs() < 0.5 && (y - ty).abs() < 0.5 {
                    println!("{:X} off={} → ({:.1},{:.1},{:.1}) 命中({:.1},{:.1})", e.handle, off, x, y, abc[1], tx, ty);
                }
            }
        }
    }
    println!("done");
}
