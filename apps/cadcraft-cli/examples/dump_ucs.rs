//! dump 图纸的 UCS、单位、比例信息，定位「天正实体坐标是 WCS 还是 UCS、制图比例从哪来」。
//! 用法：cargo run -p cadcraft-cli --example dump_ucs -- <图纸.dwg>
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let mut args = env::args();
    args.next();
    let path = PathBuf::from(args.next().expect("dwg 路径"));
    let bytes = fs::read(&path).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&bytes, &path).map_err(|e| e.to_string()).unwrap();

    let h = &d.header;
    println!("=== HEADER: UCS ===");
    for name in [
        "UCSNAME", "UCSORG", "UCSXDIR", "UCSYDIR", "UCSBASE",
        "UCSORTHOREF", "UCSORTHOVIEW", "WORLDVIEW", "UCSICON",
    ] {
        println!("  {name:14} = {:?}", h.get(name));
    }

    println!("\n=== HEADER: 单位/比例 ===");
    for name in [
        "MEASUREMENT", "INSUNITS", "LUNITS", "LUPREC",
        "DIMSCALE", "DIMLFAC", "CANNOSCALE", "CANNOSCALEVALUE",
        "PSVPSCALE", "LTSCALE", "CELTSCALE", "TEXTSIZE", "DIMTXT", "DIMASZ",
    ] {
        println!("  {name:14} = {:?}", h.get(name));
    }

    println!("\n=== UCS 表（{} 个）===", d.ucss.len());
    for u in &d.ucss {
        println!("  {:?}: org={:?} x={:?} y={:?}", u.name, u.origin, u.x_axis, u.y_axis);
    }

    println!("\n=== VPORT 配置（{} 个）===", d.vports.len());
    for v in &d.vports {
        println!("  {:?} tiles={}", v.name, v.tiles.len());
        for t in v.tiles.iter().take(4) {
            println!("    center={:?} height={:.3} aspect={:.3} twist={:.6}", t.center, t.height, t.aspect, t.twist);
        }
    }
}
