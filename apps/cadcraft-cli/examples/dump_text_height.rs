use std::env; use std::fs; use std::path::PathBuf;
use craft_dwg::tianzheng::{read_tianzheng, parse_tianzheng_fields_v9};

fn main() {
    let path = PathBuf::from(env::args().nth(1).unwrap());
    let bytes = fs::read(&path).unwrap();
    let ta = read_tianzheng(&bytes).unwrap();
    let mut texts = Vec::new();
    for e in &ta {
        let is_text = matches!(e.dxf_class.as_str(),
            "TCH_TEXT" | "TCH_MTEXT" | "cn:TDbText" | "cn:TDbMText");
        if !is_text { continue; }
        let Some(f) = parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits) else { continue; };
        let h = f.tail_fields.get(1).and_then(|s| s.parse::<f64>().ok()).unwrap_or(-1.0);
        let content = f.named_fields.iter().rev()
            .find(|(n,_)| !n.is_empty() && !n.starts_with("T20"))
            .map(|(n,_)| n.clone()).unwrap_or_default();
        texts.push((e.handle, e.dxf_class.clone(), h, f.tail_fields.len(), content));
    }
    texts.sort_by(|a,b| a.2.partial_cmp(&b.2).unwrap());
    println!("共 {} 个文字实体（按字高 tail[1] 排序）", texts.len());
    for (h, cls, height, ntail, content) in texts {
        println!("{:X} {:<12} 字高={:>8.3} tail={}字段 内容={:.24}", h, cls, height, ntail, content);
    }
}
