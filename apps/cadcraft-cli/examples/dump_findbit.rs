use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};
fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    // 40645.7 和 -7379.8 的 64bit（LE）
    let t1 = 40645.7f64.to_le_bytes();
    let t2 = (-7379.8f64).to_le_bytes();
    // 在 raw_data 里逐 bit 搜 64bit 序列
    for e in &ta {
        if e.dxf_class != "TCH_TEXT" && e.dxf_class != "TCH_MTEXT" { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        if !f.guid.contains("89F08ED8") { continue; }
        let x0 = f.fixed_fields.get(0).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let y0 = f.tail_fields.iter().filter_map(|s| s.parse::<f64>().ok()).filter(|v| v.abs()>1e14).map(|v| v/549755813888.0).next().unwrap_or(0.0);
        // 逐 bit 搜（LSB 优先，DWG 位流顺序）
        let mut hit1 = None; let mut hit2 = None;
        let data = &e.raw_data;
        for startbit in 0..data.len()*8 {
            // 读 64 bit（从 startbit 开始，LSB 优先）
            let mut buf = [0u8; 8];
            let mut ok = true;
            for i in 0..64 {
                let bit = startbit + i;
                let byte = bit / 8;
                let off = bit % 8;
                if byte >= data.len() { ok = false; break; }
                let b = (data[byte] >> off) & 1;
                if b != 0 { buf[i/8] |= 1 << (i%8); }
            }
            if ok {
                if buf == t1 && hit1.is_none() { hit1 = Some(startbit); }
                if buf == t2 && hit2.is_none() { hit2 = Some(startbit); }
            }
        }
        if hit1.is_some() || hit2.is_some() {
            println!("{} {:X} fixed0={:.0} tailY={:.1} 找到 40645.7@bit{:?} -7379.8@bit{:?} (字节{:?},{:?})", e.dxf_class, e.handle, x0, y0, hit1, hit2, hit1.map(|b| b/8), hit2.map(|b| b/8));
        }
    }
}
