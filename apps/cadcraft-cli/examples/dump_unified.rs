//! 验证统一 TianzhengReader 字段表：对比 read_tdb_text_full 与碎片化 extract_text_v9 的输出。
//!
//! 覆盖所有天正实体类（TCH_TEXT/TCH_MTEXT/TCH_ELEVATION/TCH_SHEET/TCH_COMPOSING 等），
//! 逐字段对比 内容/位置(X,Y)/字高/旋转/对齐/行距/样式ID。
//!
//! 用法：cargo run -p cadcraft-cli --example dump_unified -- <图纸.dwg>
use std::env;
use std::path::PathBuf;

use craft_dwg::tianzheng::{extract_text_v9, read_tianzheng, TianzhengReader};

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = std::fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    let mut entities = 0usize;
    let mut total_unified = 0usize;
    let mut total_old = 0usize;
    let mut mismatches = 0usize;
    let mut by_class: std::collections::BTreeMap<String, (usize, usize)> = std::collections::BTreeMap::new();

    for e in &ta {
        entities += 1;
        let unified = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
            .as_mut()
            .map(|r| r.read_tdb_text_full(&e.dxf_class))
            .unwrap_or_default();
        let old = extract_text_v9(&e.raw_data, e.handle_bits, &e.dxf_class);
        total_unified += unified.len();
        total_old += old.len();
        let entry = by_class.entry(e.dxf_class.clone()).or_insert((0, 0));

        if unified.len() != old.len() {
            mismatches += 1;
            entry.0 += 1;
            println!(
                "MISMATCH[count] {} h={:X}: unified={} old={}",
                e.dxf_class, e.handle, unified.len(), old.len()
            );
            continue;
        }
        for (i, (u, o)) in unified.iter().zip(old.iter()).enumerate() {
            let ok = u.content == o.text
                && u.position.0 == o.x
                && u.position.1 == o.y
                && u.height == o.height
                && u.rotation == o.rotation
                && u.alignment == o.alignment
                && u.line_spacing == o.line_spacing
                && u.style_id == o.style_id;
            if !ok {
                mismatches += 1;
                entry.0 += 1;
                println!(
                    "MISMATCH[field] {} h={:X} #{i}: 内容 {:?} vs {:?} | 位置 ({:.3},{:.3}) vs ({:.3},{:.3}) | 字高 {:.4} vs {:.4} | 旋转 {:.6} vs {:.6} | 对齐 {} vs {} | 行距 {:.4} vs {:.4} | 样式ID {:X} vs {:X}",
                    e.dxf_class, e.handle,
                    u.content, o.text,
                    u.position.0, u.position.1, o.x, o.y,
                    u.height, o.height,
                    u.rotation, o.rotation,
                    u.alignment, o.alignment,
                    u.line_spacing, o.line_spacing,
                    u.style_id, o.style_id,
                );
            }
        }
        if unified.len() == old.len() && unified.iter().zip(old.iter()).all(|(u, o)| {
            u.content == o.text
                && u.position.0 == o.x
                && u.position.1 == o.y
                && u.height == o.height
                && u.rotation == o.rotation
                && u.alignment == o.alignment
                && u.line_spacing == o.line_spacing
                && u.style_id == o.style_id
        }) {
            entry.1 += 1;
        }
    }

    println!("=== 汇总 ===");
    println!("实体数: {entities}");
    println!("read_tdb_text_full 文字数: {total_unified}");
    println!("extract_text_v9 文字数: {total_old}");
    println!("不一致实体数: {mismatches}");
    println!("按类 (不一致实体数 / 一致实体数):");
    for (cls, (bad, good)) in &by_class {
        println!("  {cls}: {bad} bad / {good} good");
    }
    if mismatches == 0 {
        println!("结论: read_tdb_text_full 与 extract_text_v9 完全一致");
    } else {
        println!("结论: 存在 {mismatches} 处不一致");
    }
}
