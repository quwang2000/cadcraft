use std::env; use std::fs; use std::path::PathBuf;
use cadcraft_doc::EntityKind;
fn main() {
    let p = PathBuf::from(env::args().nth(1).unwrap());
    let b = fs::read(&p).unwrap();
    cadcraft_io::dwg_worker::allow_in_process();
    let d = cadcraft_io::read(&b, &p).unwrap();
    let mut n = 0;
    for e in d.model.iter() {
        if let EntityKind::Tianzheng(t) = &e.kind {
            if t.class_name != "TCH_WALL" { continue; }
            if n >= 3 { break; }
            println!("WALL {:?}: layer={:?} color={:?} visible={} lw={:?} lt={:?} segs={}",
                e.handle, e.common.layer, e.common.color, e.common.visible, e.common.lineweight, e.common.linetype, t.segments.len());
            n += 1;
        }
    }
    // 也统计一下图层表
    println!("\n=== 图层表（前 30 层）===");
    for (i, l) in d.layers.iter().take(30).enumerate() {
        println!("  [{i}] {:?} visible={} color={:?}", l.name, l.visible(), l.color);
    }
}
