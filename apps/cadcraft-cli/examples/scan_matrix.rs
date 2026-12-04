//! 扫描所有天正实体，找 type29 非单位矩阵（含缩放/旋转/平移），打印矩阵分量。
//! 用法：cargo run -p cadcraft-cli --example scan_matrix -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use cadcraft_dwg::tianzheng::{graphic_records, read_tianzheng};

fn f64s(data: &[u8]) -> Vec<f64> {
    (0..data.len() / 8).map(|i| f64::from_le_bytes(data[i * 8..i * 8 + 8].try_into().unwrap())).collect()
}

// 4x4 矩阵：左上3x3 = 旋转+缩放，最后一列前3 = 平移
fn fmt_mat(m: &[f64]) -> String {
    if m.len() != 16 {
        return format!("len={}", m.len());
    }
    let a = |i: usize, j: usize| m[i * 4 + j];
    format!(
        "[{:+.3} {:+.3} {:+.3} | {:+.1}]\n     [{:+.3} {:+.3} {:+.3} | {:+.1}]\n     [{:+.3} {:+.3} {:+.3} | {:+.1}]",
        a(0, 0), a(0, 1), a(0, 2), a(0, 3),
        a(1, 0), a(1, 1), a(1, 2), a(1, 3),
        a(2, 0), a(2, 1), a(2, 2), a(2, 3),
    )
}

fn is_identity(v: &[f64]) -> bool {
    let ident = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    v.len() == 16 && v.iter().zip(ident).all(|(a, b)| (a - b).abs() < 1e-9)
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut found = 0usize;
    for e in &ta {
        let recs = graphic_records(&e.graphic_data);
        for (t, d) in &recs {
            if *t != 29 {
                continue;
            }
            let m = f64s(d);
            if !is_identity(&m) {
                found += 1;
                println!("===== {} handle={:X} =====", e.dxf_class, e.handle);
                println!("{}", fmt_mat(&m));
                println!();
                if found >= 20 {
                    return;
                }
            }
        }
    }
    println!("共 {found} 个非单位 type29 矩阵");
}
