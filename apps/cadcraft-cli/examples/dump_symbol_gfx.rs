use std::env; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, extract_circles, extract_polys, extract_text_entities};
fn main() {
    let b = std::fs::read(PathBuf::from(env::args().nth(1).unwrap())).unwrap();
    for e in read_tianzheng(&b).unwrap() {
        let c = &e.dxf_class;
        if c=="TCH_DRAWINGINDEX" || c=="TCH_INDEXPOINTER" || c=="TCH_ARROW" || c=="TCH_COMPOSING" {
            println!("{} h={:X} gfx={}B circles={} polys={} text38={}",
                c, e.handle, e.graphic_data.len(),
                extract_circles(&e.graphic_data).len(),
                extract_polys(&e.graphic_data).len(),
                extract_text_entities(&e.graphic_data).len());
        }
    }
}
