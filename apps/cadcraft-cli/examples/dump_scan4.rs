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
    let targets = [(110890.36f64, 17554.10), (112159.86, -446.05), (40645.72, -7379.81)];
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        if !handle.is_empty() && !format!("{:X}", e.handle).contains(&handle) { continue; }
        for off in 0..=600 {
            let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
            br.set_position_in_bits(off);
            let a = br.read_bit_double();
            let b = br.read_bit_double();
            let c = br.read_bit_double();
            // 重排 (Y,Z,X)→(X,Y,Z)=(c,a,b)
            let x = c; let y = a; let z = b;
            if !(x.is_finite() && y.is_finite() && z.is_finite()) { continue; }
            if x.abs() > 5e7 || y.abs() > 5e7 { continue; }
            for &(tx, ty) in &targets {
                if (x - tx).abs() < 0.5 && (y - ty).abs() < 0.5 {
                    println!("{:X} off={} → ({:.1},{:.1},{:.1}) 命中({:.1},{:.1})", e.handle, off, x, y, z, tx, ty);
                }
            }
        }
    }
    println!("done");
}
