use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;

// 搜 Layout2Wcs GUID {89F08ED8-8E31-4027-8575-1E50621C7787} 在 raw_data 里的位置
// （UTF-16LE 和 ASCII 两种），定位 text 流/重组流与 raw_data 的分叉点。
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let guid = "{89F08ED8-8E31-4027-8575-1E50621C7787}";
    let guid_utf16: Vec<u8> = guid.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    let guid_ascii = guid.as_bytes();

    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" && e.dxf_class != "TCH_TEXT" { continue; }
        if n >= 2 { break; }
        n += 1;
        let raw = &e.raw_data;
        println!("=== {} {:X}: raw {}B ===", e.dxf_class, e.handle, raw.len());
        // 搜 UTF-16LE
        if let Some(pos) = find_sub(raw, &guid_utf16) {
            println!("  GUID UTF-16LE @ byte {} (bit {})", pos, pos * 8);
        } else {
            println!("  GUID UTF-16LE 未找到");
        }
        // 搜 ASCII
        if let Some(pos) = find_sub(raw, guid_ascii) {
            println!("  GUID ASCII @ byte {} (bit {})", pos, pos * 8);
        } else {
            println!("  GUID ASCII 未找到");
        }
        // 搜 TDBXDATAMAP_BLOCK_BEGIN 的 UTF-16LE
        let marker = "TDBXDATAMAP_BLOCK_BEGIN_";
        let m16: Vec<u8> = marker.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        if let Some(pos) = find_sub(raw, &m16) {
            println!("  TDBXDATAMAP_BLOCK_BEGIN UTF-16LE @ byte {} (bit {})", pos, pos * 8);
        }
        // 搜 T20b2（墙字段名）
        let t20 = "T20b2";
        let t20_16: Vec<u8> = t20.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        if let Some(pos) = find_sub(raw, &t20_16) {
            println!("  T20b2 UTF-16LE @ byte {} (bit {})", pos, pos * 8);
        }
    }
}

fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() { return None; }
    (0..=hay.len() - needle.len()).find(|&i| &hay[i..i + needle.len()] == needle)
}
