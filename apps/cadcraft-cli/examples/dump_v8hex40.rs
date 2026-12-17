use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        println!("=== WALL {:X} ===", e.handle);
        for (i, byte) in e.raw_data.iter().take(40).enumerate() {
            println!("  byte{:02} (bit{}..{}) = 0x{:02x} = {:08b}", i, i*8, i*8+7, byte, byte);
        }
        break;
    }
}
