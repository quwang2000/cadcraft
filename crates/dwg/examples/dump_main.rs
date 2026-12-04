//! 提取天正实体 main 流，递归解析字段容器（类型 100=嵌套），定位「位置点」。
//! 用法：cargo run -p cadcraft-dwg --example dump_main -- <图纸.dwg> [类名]
use std::env;
use std::fs;
use std::io::Cursor;

use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

/// 递归读字段容器（TEntityFields::DwgOut）。返回读完后 reader 停在容器末尾。
fn read_fields(br: &mut DwgBitReader, depth: usize, count: i32) {
    for _ in 0..count {
        let before = br.position_in_bits();
        let ty = br.read_raw_char();
        let indent = "  ".repeat(depth);
        match ty {
            0 => { let v = br.read_bit(); println!("{indent}[ty0] @{before} bool={v}"); }
            1 | 2 => { let v = br.read_raw_char(); println!("{indent}[ty{ty}] @{before} char={v}"); }
            3 => { let v = br.read_raw_char(); println!("{indent}[ty3] @{before} byte={v}"); }
            4 => { let v = br.read_bit_short(); println!("{indent}[ty4] @{before} u16={v}"); }
            5 => { let v = br.read_bit_short(); println!("{indent}[ty5] @{before} i16={v}"); }
            6 => { let v = br.read_bit_long(); println!("{indent}[ty6] @{before} i32={v}"); }
            100 => {
                // 嵌套 TEntityFields：字段数 + 递归
                let n = br.read_bit_long();
                println!("{indent}[ty100] @{before} 嵌套字段数={n}");
                read_fields(br, depth + 1, n);
            }
            101 => { let v = br.read_variable_text(); println!("{indent}[ty101] @{before} string={v:?}"); }
            200..=210 => { let v = br.read_bit_double(); println!("{indent}[ty{ty}] @{before} double={v:.6}"); }
            _ => { println!("{indent}[ty{ty}] @{before} (default)"); }
        }
    }
}

fn main() {
    let mut args = env::args();
    args.next();
    let path = args.next().expect("dwg 路径");
    let cls: Vec<String> = args.collect();
    let bytes = fs::read(&path).unwrap();

    let outcome = acadrust::DwgReader::from_stream_with_options(
        Cursor::new(&bytes),
        acadrust::DwgReadOptions::failsafe(),
    )
    .read_with_stats()
    .map_err(|e| format!("DWG: {e}"))
    .unwrap();

    let mut shown = 0usize;
    for e in outcome.document.entities() {
        let (dxf_class, raw_data, handle_bits) = match e {
            acadrust::entities::EntityType::Unknown(u) => {
                (u.dxf_name.clone(), u.raw_dwg_data.clone().unwrap_or_default(), u.dwg_handle_bits)
            }
            _ => continue,
        };
        if !cls.is_empty() && !cls.iter().any(|c| dxf_class.eq_ignore_ascii_case(c)) {
            continue;
        }
        let total_bits = (raw_data.len() as i64) * 8 - handle_bits;
        let flag_pos = total_bits - 1;
        let mut br = DwgBitReader::new(raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        br.set_position_in_bits(flag_pos);
        if !br.read_bit() {
            continue;
        }
        let mut length = flag_pos - 16;
        br.set_position_in_bits(length);
        let mut str_size = br.read_raw_ushort() as i64;
        if str_size & 0x8000 != 0 {
            length -= 16;
            br.set_position_in_bits(length);
            str_size &= 0x7fff;
            let hi = br.read_raw_ushort() as i64;
            str_size += (hi & 0xffff) << 15;
        }
        let main_bits = length - str_size;
        println!("=== {dxf_class} main流={main_bits}bit ===");

        let mut br = DwgBitReader::new(raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let count = br.read_bit_long();
        println!("字段数={count}");
        read_fields(&mut br, 0, count);
        let after = br.position_in_bits();
        println!("字段容器后 @{after}bit，剩余 {}bit", main_bits - after);

        // 之后依次读：挤出方向（AcDbEntity 标准字段），再尝试位置点
        let extr = br.read_bit_extrusion();
        println!("挤出方向: ({:.3},{:.3},{:.3}) @{}bit", extr.x, extr.y, extr.z, br.position_in_bits());
        let (px, py, pz) = (br.read_bit_double(), br.read_bit_double(), br.read_bit_double());
        println!("位置点 3BD: ({px:.3}, {py:.3}, {pz:.3}) @{}bit", br.position_in_bits());

        shown += 1;
        if shown >= 3 {
            break;
        }
    }
}
