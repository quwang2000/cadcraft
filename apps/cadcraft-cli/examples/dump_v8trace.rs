//! 精确追踪 V8 墙（版本<=7 明文路径）的 main 流反序列化顺序。
//! 依据 sys24 dwgInFields@TDbWall (0x1c1db700) 伪代码的 arg_48<=7 分支：
//!   readPoint3d(起点) readPoint3d(终点) readDouble(墙高) readInt32(顶点数)
//!   readDouble×3 readSoftPointer×6 readByte(标志) …
use std::env;
use std::path::PathBuf;
use craft_dwg::tianzheng::read_tianzheng;
use acadrust::io::dwg::dwg_stream_readers::bit_reader::DwgBitReader;
use acadrust::io::dwg::DwgVersion;
use acadrust::types::DxfVersion;

fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    let ta = read_tianzheng(&b).unwrap();
    let mut n = 0;
    for e in &ta {
        if e.dxf_class != "TCH_WALL" { continue; }
        if n >= 2 { break; }
        println!("===== TCH_WALL {:X} raw={}B =====", e.handle, e.raw_data.len());
        let mut br = DwgBitReader::new(e.raw_data.clone(), DwgVersion::AC24, DxfVersion::AC1032);
        let ot = br.read_object_type();
        let ver_entity = br.read_byte();
        println!("  ot={}  TEntityBase ver={}  @{}", ot, ver_entity, br.position_in_bits());
        let d1 = br.read_bit_double();
        println!("  TEntityBase double[0x08] = {:.4}  @{}", d1, br.position_in_bits());
        let ver_wall = br.read_byte();
        println!("  TDbWall ver = {}  @{}", ver_wall, br.position_in_bits());
        // 起点 Point3d = 3× BD double（流序 Y,Z,X，readPoint3d vtable 0x1a8）
        let p0 = br.position_in_bits();
        let sy = br.read_bit_double();
        let sz = br.read_bit_double();
        let sx = br.read_bit_double();
        println!("  起点 @{} (流序Y,Z,X)=({:.4},{:.4},{:.4}) => (X,Y,Z)=({:.4},{:.4},{:.4})", p0, sy, sz, sx, sx, sy, sz);
        let ey = br.read_bit_double();
        let ez = br.read_bit_double();
        let ex = br.read_bit_double();
        println!("  终点 (流序Y,Z,X)=({:.4},{:.4},{:.4}) => (X,Y,Z)=({:.4},{:.4},{:.4}) @{}", ey, ez, ex, ex, ey, ez, br.position_in_bits());
        let h = br.read_bit_double();
        println!("  墙高 = {:.4}  @{}", h, br.position_in_bits());
        let vc = br.read_bit_long();
        println!("  顶点数(int32 0x138) = {}  @{}", vc, br.position_in_bits());
        for i in 0..3 {
            let d = br.read_bit_double();
            println!("  dim[{}] = {:.4}  @{}", i, d, br.position_in_bits());
        }
        // bulge 写回（无流读），6 软指针 readSoftPointer(0x98)=read_handle
        for i in 0..6 {
            let hh = br.read_handle();
            println!("  softptr[{}] = {:X}  @{}", i, hh, br.position_in_bits());
        }
        let flag = br.read_byte();
        println!("  标志byte = 0x{:02x}  @{}", flag, br.position_in_bits());
        n += 1;
    }
}
