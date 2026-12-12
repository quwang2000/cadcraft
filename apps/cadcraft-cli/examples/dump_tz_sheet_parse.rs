//! TDbSheet 反序列化器验证：按汇编序列化顺序「跳过 writeByte(8bit) + 读 writeString 加密字段」交替解析 text 流。
//! 目标：验证能否读到列宽(double@+0x58)/行高(double@+0x20)，对照 Frida 实测值。
//! 用法：cargo run -p cadcraft-cli --example dump_tz_sheet_parse -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;
use cadcraft_dwg::tianzheng::{decrypt_v9_str, extract_text_stream, read_tianzheng};

fn dec(s: &str) -> String {
    match decrypt_v9_str(s) {
        Some(v) => String::from_utf8_lossy(&v).into_owned(),
        None => format!("<明文:{s}>"),
    }
}

fn main() {
    let path = PathBuf::from(env::args().nth(1).expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    for e in &ta {
        if !e.dxf_class.eq_ignore_ascii_case("TCH_SHEET") {
            continue;
        }
        let Some(text) = extract_text_stream(&e.raw_data, e.handle_bits) else { continue };
        let mut br = DwgBitReader::new(text.to_vec(), DwgVersion::AC24, DxfVersion::AC1032);
        let total = (text.len() as i64) * 8;
        println!("=== TCH_SHEET {:X} (text {} bits) ===", e.handle, total);
        

        // 产品 GUID（明文 writeString）
        let guid = br.read_variable_text();
        println!("[{:4}] 产品GUID = {}", br.position_in_bits(), guid);

        // TEntityBase 版本标记（writeByte 8bit）
        println!("[{:4}] TEntityBase 版本标记 byte = {}", br.position_in_bits(), br.read_byte());

        // 布局 GUID（加密）
        let s = br.read_variable_text();
        println!("[{:4}] 布局GUID = {}", br.position_in_bits(), dec(&s));
        // 随机数（加密，版本>19）
        let s = br.read_variable_text();
        println!("[{:4}] 随机数 = {}", br.position_in_bits(), dec(&s));
        // double +0x08 / +0x10（加密）
        let s = br.read_variable_text();
        println!("[{:4}] +0x08 = {}", br.position_in_bits(), dec(&s));
        let s = br.read_variable_text();
        println!("[{:4}] +0x10 = {}", br.position_in_bits(), dec(&s));
        // 软指针标志（加密）
        let s = br.read_variable_text();
        println!("[{:4}] 软指针标志 = {}", br.position_in_bits(), dec(&s));

        // TEntityFields/TDbXDataMap：明文 writeString，读到 GUID 停止
        let mut assoc = String::new();
        for _ in 0..40 {
            let s = br.read_variable_text();
            if s.starts_with('{') && s.ends_with('}') {
                assoc = s;
                break;
            }
            println!("[{:4}] 字段容器明文 = {:?}", br.position_in_bits(), s);
        }
        println!("[{:4}] assoc_guid = {}", br.position_in_bits(), assoc);

        // tail: byte@+0x120（加密）
        let s = br.read_variable_text();
        println!("[{:4}] byte@+0x120 = {}", br.position_in_bits(), dec(&s));

        // sub_1c2b6821 版本标记（writeByte）
        println!("[{:4}] TDbSheet 版本标记 byte = {}", br.position_in_bits(), br.read_byte());

        // 表级 TGridStyle：版本标记 + 版本（writeByte×2）+ 位标志 + 位控字段
        println!("[{:4}] TGridStyle 版本标记 byte = {}", br.position_in_bits(), br.read_byte());
        println!("[{:4}] TGridStyle 版本 byte = {}", br.position_in_bits(), br.read_byte());
        let flag_s = br.read_variable_text();
        let flag = dec(&flag_s).parse::<u32>().unwrap_or(0);
        println!("[{:4}] TGridStyle 位标志 = {}", br.position_in_bits(), flag);
        if flag & 1 != 0 { let s = br.read_variable_text(); println!("[{:4}]   +0x04 = {}", br.position_in_bits(), dec(&s)); }
        if flag & 2 != 0 { let s = br.read_variable_text(); println!("[{:4}]   +0x08 = {}", br.position_in_bits(), dec(&s)); }
        // bit2 -> hardpointer (main 流，text 流无)
        if flag & 8 != 0 { let s = br.read_variable_text(); println!("[{:4}]   +0x18(ushort) = {}", br.position_in_bits(), dec(&s)); }
        if flag & 0x10 != 0 { let s = br.read_variable_text(); println!("[{:4}]   +0x1a = {}", br.position_in_bits(), dec(&s)); }
        if flag & 0x20 != 0 { let s = br.read_variable_text(); println!("[{:4}]   +0x20 行距 = {}", br.position_in_bits(), dec(&s)); }
        if flag & 0x40 != 0 { let s = br.read_variable_text(); println!("[{:4}]   +0x28 字高 = {}", br.position_in_bits(), dec(&s)); }
        let s = br.read_variable_text();
        println!("[{:4}]   +0x30 = {}", br.position_in_bits(), dec(&s));

        // TDividerStyle ×3
        for i in 0..3 {
            let s = br.read_variable_text();
            let dt = dec(&s);
            println!("[{:4}] TDividerStyle[{i}] type = {}", br.position_in_bits(), dt);
            if dt == "1" {
                let s = br.read_variable_text();
                println!("[{:4}]    ushort = {}", br.position_in_bits(), dec(&s));
                // hardpointer (main)
                let s = br.read_variable_text();
                println!("[{:4}]    double分隔线 = {}", br.position_in_bits(), dec(&s));
            }
        }

        // TSheetTitle: TSheetRow(TDividerStyle + byte@0x18 + double@0x20行高 + byte@0x28) + TGridCell + byte@0x80
        let s = br.read_variable_text();
        let tt = dec(&s);
        println!("[{:4}] TSheetTitle TDividerStyle type = {}", br.position_in_bits(), tt);
        if tt == "1" {
            let s = br.read_variable_text();
            println!("[{:4}]    ushort = {}", br.position_in_bits(), dec(&s));
            let s = br.read_variable_text();
            println!("[{:4}]    double分隔线 = {}", br.position_in_bits(), dec(&s));
        }
        let s = br.read_variable_text();
        println!("[{:4}] TSheetTitle +0x18 = {}", br.position_in_bits(), dec(&s));
        let s = br.read_variable_text();
        println!("[{:4}] TSheetTitle +0x20 行高 = {}", br.position_in_bits(), dec(&s));
        let s = br.read_variable_text();
        println!("[{:4}] TSheetTitle +0x28 = {}", br.position_in_bits(), dec(&s));
        // TGridCell: ushort + 文字 + hardpointer
        let s = br.read_variable_text();
        println!("[{:4}] TGridCell ushort = {}", br.position_in_bits(), dec(&s));
        let txt = br.read_variable_text();
        println!("[{:4}] TGridCell 文字 = {:?}", br.position_in_bits(), txt);
        let s = br.read_variable_text();
        println!("[{:4}] TSheetTitle +0x80 = {}", br.position_in_bits(), dec(&s));

        // 列列表
        let s = br.read_variable_text();
        let col_count = dec(&s).parse::<usize>().unwrap_or(0);
        println!("[{:4}] 列数 = {}", br.position_in_bits(), col_count);
        let mut col_widths = Vec::new();
        for i in 0..col_count.min(20) {
            // TSheetColumn: TGridStyle + TDividerStyle(+0x38) + byte@0x50 + double@0x58
            println!("[{:4}] 列[{i}] 版本标记 byte = {}", br.position_in_bits(), br.read_byte());
            println!("[{:4}] 列[{i}] 版本 byte = {}", br.position_in_bits(), br.read_byte());
            let fs = br.read_variable_text();
            let f = dec(&fs).parse::<u32>().unwrap_or(0);
            println!("[{:4}] 列[{i}] TGridStyle 位标志 = {}", br.position_in_bits(), f);
            if f & 1 != 0 { let s = br.read_variable_text(); println!("[{:4}]    +0x04 = {}", br.position_in_bits(), dec(&s)); }
            if f & 2 != 0 { let s = br.read_variable_text(); println!("[{:4}]    +0x08 = {}", br.position_in_bits(), dec(&s)); }
            if f & 8 != 0 { let s = br.read_variable_text(); println!("[{:4}]    +0x18 = {}", br.position_in_bits(), dec(&s)); }
            if f & 0x10 != 0 { let s = br.read_variable_text(); println!("[{:4}]    +0x1a = {}", br.position_in_bits(), dec(&s)); }
            if f & 0x20 != 0 { let s = br.read_variable_text(); println!("[{:4}]    +0x20 行距 = {}", br.position_in_bits(), dec(&s)); }
            if f & 0x40 != 0 { let s = br.read_variable_text(); println!("[{:4}]    +0x28 字高 = {}", br.position_in_bits(), dec(&s)); }
            let s = br.read_variable_text();
            println!("[{:4}]    +0x30 = {}", br.position_in_bits(), dec(&s));
            // TDividerStyle(+0x38)
            let s = br.read_variable_text();
            let dt = dec(&s);
            println!("[{:4}] 列[{i}] TDividerStyle type = {}", br.position_in_bits(), dt);
            if dt == "1" {
                let s = br.read_variable_text();
                println!("[{:4}]    ushort = {}", br.position_in_bits(), dec(&s));
                let s = br.read_variable_text();
                println!("[{:4}]    double分隔线 = {}", br.position_in_bits(), dec(&s));
            }
            // byte@0x50
            let s = br.read_variable_text();
            println!("[{:4}] 列[{i}] +0x50 = {}", br.position_in_bits(), dec(&s));
            // double@0x58 列宽
            let s = br.read_variable_text();
            let w = dec(&s);
            println!("[{:4}] 列[{i}] 列宽(+0x58) = {}", br.position_in_bits(), w);
            col_widths.push(w);
        }
        println!("列宽 = {:?}", col_widths);
        println!();
    }
}
