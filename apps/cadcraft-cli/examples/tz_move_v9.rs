//! 端到端：真正天正格式（V9）改墙坐标落盘闭环。
//!
//! 读真正图纸 → 平移第一个 TCH_WALL 坐标 (dx,dy) → 保存副本 → 再读副本验证坐标平移。
//! 用法：`cargo run -p cadcraft-cli --example tz_move_v9 -- <图纸.dwg> <副本.dwg>`
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_doc::Handle;
use cadcraft_dwg::tianzheng::{decode_coord_mm, parse_tianzheng_fields_v9, read_tianzheng};

const DX: f64 = 1000.0;
const DY: f64 = 2000.0;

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
    let bytes = fs::read(&src).unwrap();

    // 找第一个 TCH_WALL 的 handle
    let ta = read_tianzheng(&bytes).unwrap();
    let wall = ta.iter().find(|e| e.dxf_class == "TCH_WALL").expect("无墙");
    let handle = wall.handle;
    let before = wall_coords(&bytes, handle);
    println!("墙 {:X} 移动前坐标 {} 个: {:?}", handle, before.len(), before);

    // 读 → 改 → 存
    let mut d = cadcraft_io::read(&bytes, &src).map_err(|e| e.to_string()).unwrap();
    let ok = cadcraft_io::move_tianzheng_wall_v9(&mut d, Handle(handle), DX, DY);
    println!("move_tianzheng_wall_v9 = {ok}");
    assert!(ok);
    let out = cadcraft_io::write(&d, &dst).map_err(|e| e.to_string()).unwrap();
    fs::write(&dst, out).unwrap();
    println!("已保存副本 {}", dst.display());

    // 再读副本验证
    let bytes2 = fs::read(&dst).unwrap();
    let after = wall_coords(&bytes2, handle);
    println!("墙 {:X} 移动后坐标 {} 个: {:?}", handle, after.len(), after);

    assert_eq!(before.len(), after.len());
    // 序列 = [常量, Y1, X1, Y2, X2]：常量不变，Y 加 DY，X 加 DX
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        let expect = match i {
            0 => *b,                     // 常量（9100000100000080）不变
            n if (n - 1) % 2 == 0 => b + DY, // Y1 / Y2
            _ => b + DX,                 // X1 / X2
        };
        assert!((a - expect).abs() < 0.01, "[{i}] before={b} after={a} expect={expect}");
    }
    println!("✅ 闭环成立：dx={DX}mm dy={DY}mm 平移落盘并再读一致");
}
