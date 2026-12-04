//! 端到端：真正天正格式（V9）改单段墙坐标落盘闭环。
//!
//! 读真正图纸 → 改第一个 TCH_WALL 第 0 段坐标 → 保存副本 → 再读副本验证该段坐标。
//! 用法：`cargo run -p cadcraft-cli --example tz_setseg -- <图纸.dwg> <副本.dwg>`
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::Handle;
use cadcraft_dwg::tianzheng::{decode_coord_mm, parse_tianzheng_fields_v9, read_tianzheng};

const DX: f64 = 500.0;
const DY: f64 = 700.0;

fn wall_coords(bytes: &[u8], handle: u64) -> Vec<f64> {
    let ta = read_tianzheng(bytes).unwrap();
    for e in &ta {
        if e.dxf_class == "TCH_WALL" && e.handle == handle {
            let f = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits).unwrap();
            return f.tail_fields.iter().filter_map(|s| decode_coord_mm(s)).collect();
        }
    }
    panic!("未找到墙 {:X}", handle);
}

fn main() {
    let mut args = env::args();
    args.next();
    let src = PathBuf::from(args.next().expect("源图纸"));
    let dst = PathBuf::from(args.next().expect("副本路径"));
    cadcraft_io::dwg_worker::allow_in_process();
    let bytes = fs::read(&src).unwrap();

    let ta = read_tianzheng(&bytes).unwrap();
    let wall = ta.iter().find(|e| e.dxf_class == "TCH_WALL").expect("无墙");
    let handle = wall.handle;
    let before = wall_coords(&bytes, handle);
    println!("墙 {:X} 改前坐标 {} 个: {:?}", handle, before.len(), before);

    // 坐标序列 = [常量, Y1, X1, Y2, X2, ...]：段0 的 (Y1,X1,Y2,X2) 在索引 1..5
    assert!(before.len() >= 5, "坐标太少");
    let (y1, x1, y2, x2) = (before[1], before[2], before[3], before[4]);

    // 改段0 坐标 = 旧值 + (DX, DY)
    let mut d = cadcraft_io::read(&bytes, &src).map_err(|e| e.to_string()).unwrap();
    let ok = cadcraft_io::set_tianzheng_segment_v9(&mut d, Handle(handle), 0, x1 + DX, y1 + DY, x2 + DX, y2 + DY);
    println!("set_tianzheng_segment_v9 = {ok}");
    assert!(ok);
    let out = cadcraft_io::write(&d, &dst).map_err(|e| e.to_string()).unwrap();
    fs::write(&dst, out).unwrap();
    println!("已保存副本 {}", dst.display());

    // 再读副本验证
    let bytes2 = fs::read(&dst).unwrap();
    let after = wall_coords(&bytes2, handle);
    println!("墙 {:X} 改后坐标 {} 个: {:?}", handle, after.len(), after);

    assert_eq!(before.len(), after.len());
    // 常量不变；段0 的 Y 加 DY、X 加 DX；其余段不变
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        let expect = match i {
            0 => *b,                          // 常量不变
            1 | 3 => b + DY,                  // 段0 Y1/Y2
            2 | 4 => b + DX,                  // 段0 X1/X2
            _ => *b,                          // 其余段不变
        };
        assert!((a - expect).abs() < 0.01, "[{i}] before={b} after={a} expect={expect}");
    }
    println!("✅ 闭环成立：段0 平移 dx={DX}mm dy={DY}mm 落盘并再读一致，其余段不变");
}
