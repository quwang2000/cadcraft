//! dump 天正字段表：列出所有天正实体类名，并对目标实体（给排水 TCH_PIPE* / TCH_PUMP /
//! TCH_POOL 等 + 建筑 TDbSheet/TDbDimension/TDbAxisLabelSet）dump fixed/named/tail 完整列表
//! （含解密值），用于确定字段分布后实现字段表方法。
//! 用法：cargo run -p cadcraft-cli --example dump_fields -- "<图纸.dwg>"
use std::env;
use std::fs;
use std::path::PathBuf;

use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, read_tianzheng, TianzhengReader};

/// 目标实体类名（含 cn:TDb* 报存形态）。给排水/机电优先匹配，其次建筑。
fn is_target(dxf_class: &str) -> Option<&'static str> {
    let c = dxf_class.to_ascii_uppercase();
    if c.contains("HVACDUCT") {
        Some("TDbHvacDuct")
    } else if c.contains("HVACDIMENSION") {
        Some("TDbHvacDimension")
    } else if c.contains("HVACFITTING") || c.contains("HFITTING") {
        Some("TDbHvacFitting")
    } else if c.contains("CABLETRY") {
        Some("TDbECabletry")
    } else if c.contains("UNDERLYING") || c.contains("SURFACE") {
        Some("TDbUnderlyingSurface")
    } else if c.contains("EEQUIPMENT") {
        Some("TDbEEquipment")
    } else if c.contains("EFITTING") {
        Some("TDbEFitting")
    } else if c.contains("PIPE") && c.contains("VALVE") {
        Some("TDbPipeValve")
    } else if c.contains("PIPE") && c.contains("FITTING") {
        Some("TDbPipeFitting")
    } else if c.contains("PIPE") {
        Some("TDbPipe")
    } else if c.contains("PUMP") {
        Some("TDbPump")
    } else if c.contains("POOL") {
        Some("TDbPool")
    } else if c.contains("EQUIPMENT") {
        Some("TDbEquipment")
    } else if c.contains("TANK") {
        Some("TDbWaterTank")
    } else if c.contains("WELL") {
        Some("TDbWell")
    } else if c.contains("RADIATOR") {
        Some("TDbRadiator")
    } else if c.contains("FIRE") && c.contains("EXTINGUISHER") {
        Some("TDbFireExtinguisher")
    } else if c.contains("SHEET") {
        Some("TDbSheet")
    } else if c.contains("DIMENSION") {
        Some("TDbDimension")
    } else if c.contains("AXIS") && c.contains("LABEL") {
        Some("TDbAxisLabelSet")
    } else if c.contains("MULTILEADER") {
        Some("TDbSymbMultiLeader")
    } else if c.contains("COMPOSING") {
        Some("TDbSymbComposing")
    } else if c.contains("ARROW") {
        Some("TDbSymbArrow")
    } else if c.contains("WALL") {
        Some("TDbWall")
    } else if c.contains("STRU") && c.contains("BEAM") {
        Some("TDbStruBeam")
    } else if c.contains("STRU") && c.contains("SLAB") {
        Some("TDbStruFloorSlab")
    } else if c.contains("STRU") && c.contains("HOLE") {
        Some("TDbStruHole")
    } else if c.contains("STRU") && c.contains("STIRRUP") {
        Some("TDbStruStirrup")
    } else if c.contains("STRU") && c.contains("REIN") {
        Some("TDbStruReinBar")
    } else if c.contains("STRU") {
        Some("TDbStru")
    } else {
        None
    }
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();

    // 先统计全部天正实体类名分布（发现实际存在的给排水类）。
    let mut all_classes = std::collections::BTreeMap::new();
    for e in &ta {
        *all_classes.entry(e.dxf_class.clone()).or_insert(0usize) += 1;
    }
    println!("=== 全部天正实体类名分布（{} 类）===", all_classes.len());
    for (c, n) in &all_classes {
        println!("  {c}: {n}");
    }

    // 目标实体类名分布
    let mut classes = std::collections::BTreeMap::new();
    for e in &ta {
        if is_target(&e.dxf_class).is_some() {
            *classes.entry(e.dxf_class.clone()).or_insert(0usize) += 1;
        }
    }
    println!("\n=== 目标实体类名分布 ===");
    for (c, n) in &classes {
        println!("  {c}: {n}");
    }

    let mut count = 0;
    for e in &ta {
        let Some(kind) = is_target(&e.dxf_class) else { continue };
        if count >= 40 {
            println!("\n...（截断，只显示前 40 个目标实体）");
            break;
        }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue };
        let ver = TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
            .map(|r| (r.version, r.field_version));

        println!("\n======================================================");
        println!("{} 类={} handle={:X} 版本={:?} raw={}B", kind, e.dxf_class, e.handle, ver, e.raw_data.len());
        println!("guid        = {}", f.guid);
        println!("assoc_guid  = {}", f.assoc_guid);
        println!("fixed({}) = {:?}", f.fixed_fields.len(), f.fixed_fields);
        println!("named({}):", f.named_fields.len());
        for (i, (n, v)) in f.named_fields.iter().enumerate() {
            let nn: String = n.chars().take(40).collect();
            let vv: String = v.chars().take(40).collect();
            println!("    named[{i}] = ({nn:?}, {vv:?})");
        }
        println!("tail({}) = {:?}", f.tail_fields.len(), f.tail_fields);
        count += 1;
    }
}
