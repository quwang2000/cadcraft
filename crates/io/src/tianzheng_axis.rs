//! 天正轴号组（`TCH_AXIS_LABEL` / `TDbAxisLabelSet`，V8 明文格式）布局。
//!
//! 布局逆自 `tch_kernal.arx`（sys24x64）：
//! - `dwgInFields@TDbAxisLabelSet(0x1c2347a0)`：轴线段起终点在 main 流
//!   `+0x160/+0x178`（Point2d，流序 Y,X），凸度 `+0x158`；轴号记录列表 `+0x1a0` 每条
//!   `flag(u16) + string + f64 + [可选 f64×4]`；组属性 `+0x150` 位标志（bit2/bit3 隐藏
//!   起始/末端轴号），末尾 `+0x1e0/+0x1e8/+0x1f0/+0x1f8` 四个 double：起/末端默认引线长度
//!   与轴号圆圈半径（图纸单位，×图元比例成 mm）。
//! - `GetAxis(0x1c229c80)`：第 i 条轴线 = 基轴沿切线顺时针法线 `(dy,-dx)` 平移
//!   `Σ_{j<i} record[j].+0x10`；标志 bit10/bit11 时再沿轴方向收/放端点。
//! - `GetLabelCenter(0x1c22f9e0)` / `GetLeaderLen(0x1c22fc30)` / `GetCirRadius(0x1c22a130)`：
//!   每条轴线两端各可放一个轴号：从轴线端点沿轴向外伸 `引线长度` 到圆圈边缘，再外移
//!   `圆圈半径` 到圆心。因此圆圈在轴线延长线上，引线从轴线端点连到圆圈边缘。
//! - 记录 flag bit7/bit8 覆盖两端引线长度（`+0x18/+0x20`）；bit1/bit2 隐藏该轴起始/末端
//!   轴号；组标志 bit2/bit3 隐藏整组起始/末端轴号。

use craft_dwg::tianzheng::{parse_tianzheng_fields_v9, TianzhengFields};

/// 单个轴号组的布局结果（坐标、半径均 mm）。
#[derive(Clone, Debug, Default)]
pub(super) struct AxisLabelLayout {
    pub circles: Vec<(f64, f64, f64, f64)>,
    pub texts: Vec<AxisLabelText>,
    pub leaders: Vec<(f64, f64, f64, f64, f64, f64)>,
}

/// 轴号文字（已按图元比例换算为 mm）。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct AxisLabelText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

/// MSB-first 位流读取器（只实现轴号组 main 流用到的读法，与 acadrust `DwgBitReader` 一致）。
struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }

    fn set_position_in_bits(&mut self, bit: usize) {
        self.bit = bit;
    }

    fn read_bits(&mut self, n: u32) -> u64 {
        let mut v = 0u64;
        for _ in 0..n {
            let Some(byte) = self.data.get(self.bit / 8) else {
                self.bit += 1;
                v <<= 1;
                continue;
            };
            let bit = (byte >> (7 - (self.bit % 8))) & 1;
            v = (v << 1) | u64::from(bit);
            self.bit += 1;
        }
        v
    }

    fn read_byte(&mut self) -> u8 {
        self.read_bits(8) as u8
    }

    fn read_raw_short(&mut self) -> i16 {
        i16::from_le_bytes([self.read_byte(), self.read_byte()])
    }

    fn read_bs(&mut self) -> i32 {
        match self.read_bits(2) {
            0 => i32::from(self.read_raw_short()),
            1 => i32::from(self.read_byte()),
            2 => 0,
            _ => 256,
        }
    }

    fn read_raw_double(&mut self) -> f64 {
        let mut arr = [0u8; 8];
        for b in &mut arr {
            *b = self.read_byte();
        }
        f64::from_le_bytes(arr)
    }

    fn read_bit_double(&mut self) -> f64 {
        match self.read_bits(2) {
            0 => self.read_raw_double(),
            1 => 1.0,
            _ => 0.0,
        }
    }

    /// R2010+ 对象类型（与 `acadrust::DwgBitReader::read_object_type` 一致）。
    fn read_object_type(&mut self) -> i16 {
        match self.read_bits(2) {
            0 => i16::from(self.read_byte()),
            1 => 0x1F0 + i16::from(self.read_byte()),
            _ => self.read_raw_short(),
        }
    }
}

/// 轴号组 main 流里的轴线起终点与组标志。
struct AxisMain {
    p1: (f64, f64),
    p2: (f64, f64),
    /// `+0x150` 组位标志（bit2=隐藏起始侧轴号，bit3=隐藏末端侧轴号）。
    global_flags: u16,
}

fn axis_main(raw_data: &[u8]) -> Option<AxisMain> {
    let mut r = BitReader::new(raw_data);
    let _tc = r.read_object_type();
    let _ver = r.read_byte();
    let _d08 = r.read_bit_double();
    let _d10 = r.read_bit_double();
    let _vt = r.read_byte();
    let _fl = r.read_byte();
    let base = r.bit;
    let coord = |v: f64| v.is_finite() && v.abs() > 2000.0 && v.abs() < 1e7;
    for off in 0..1024usize {
        r.set_position_in_bits(base + off);
        let v = r.read_byte();
        if !(5..=30).contains(&v) {
            continue;
        }
        for skip in [0usize, 2, 64, 66] {
            r.set_position_in_bits(base + off + 8 + skip);
            let y1 = r.read_raw_double();
            let x1 = r.read_raw_double();
            if !coord(y1) || !coord(x1) {
                continue;
            }
            let y2 = r.read_raw_double();
            let x2 = r.read_raw_double();
            if coord(y2) && coord(x2) {
                let arg_pos = base + off;
                let global_flags = parse_global_flags(&mut r, arg_pos);
                return Some(AxisMain { p1: (x1, y1), p2: (x2, y2), global_flags });
            }
        }
    }
    None
}

/// 从 `arg_pos` 往前找 `class version(byte) + 组标志(BS bit-short)`，要求正好在
/// 轴线段记录前结束；找不到时按默认 0（两侧都显示）处理。
fn parse_global_flags(r: &mut BitReader, arg_pos: usize) -> u16 {
    let lo = arg_pos.saturating_sub(64);
    let mut found = None;
    for start in lo..arg_pos {
        r.set_position_in_bits(start);
        let ver = r.read_byte();
        if !(1..=7).contains(&ver) {
            continue;
        }
        let flags = if ver >= 3 {
            r.read_bs()
        } else {
            i32::from(r.read_byte())
        };
        let after = r.bit + if ver > 6 { 8 } else { 0 };
        if after == arg_pos
            && flags >= 0
            && (flags & !0x7f) == 0
            && found.is_none_or(|(_, f): (u8, u16)| flags > i32::from(f))
        {
            found = Some((ver, flags as u16));
        }
    }
    found.map(|(_, f)| f).unwrap_or(0)
}

/// 解析 V9 加密字段里的 double（允许偶发尾缀 `-N` 精度位，同 craft-dwg `parse_v9_f64`）。
fn parse_f64(s: &str) -> Option<f64> {
    if let Ok(v) = s.parse::<f64>() {
        return Some(v);
    }
    let b = s.as_bytes();
    if b.len() >= 2 && b[b.len() - 2] == b'-' && b[b.len() - 1].is_ascii_digit() {
        return s[..s.len() - 2].parse::<f64>().ok();
    }
    None
}

/// 单条轴号记录（对应一条轴线）。
#[derive(Clone, Debug, Default, PartialEq)]
struct AxisRecord {
    flag: u16,
    /// 到下一条轴线的偏移量（沿基轴切线顺时针法线，mm；最后一条为 0）。
    next_offset: f64,
    /// 两端引线长度覆盖值（图纸单位）；标志 bit7/bit8 时存在。
    leader_override: [Option<f64>; 2],
    /// 轴线起点/终点沿轴方向收放（图纸单位）；标志 bit10/bit11 时存在。
    trim_start: Option<f64>,
    trim_end: Option<f64>,
}

/// 解析后的轴号组字段（尾字段 + 轴线起终点 + 组标志）。
#[derive(Clone, Debug, Default)]
struct ParsedAxis {
    p1: (f64, f64),
    p2: (f64, f64),
    bulge: f64,
    global_flags: u16,
    default_leader: [f64; 2],
    radius: f64,
    labels: Vec<String>,
    records: Vec<AxisRecord>,
    hide_all_text: bool,
}

/// 从 `parse_tianzheng_fields_v9` 的字段里解析轴号记录与属性。
fn parse_axis_fields(
    fields: &TianzhengFields,
    main: &AxisMain,
) -> Option<ParsedAxis> {
    let tail = &fields.tail_fields;
    let n = tail.get(2)?.parse::<usize>().ok()?.clamp(1, 256);
    let bulge = tail.get(1).and_then(|s| parse_f64(s)).unwrap_or(0.0);
    let mut pos = 3usize;
    let mut records = Vec::with_capacity(n);
    for _ in 0..n {
        let flag = tail.get(pos)?.parse::<u16>().ok()?;
        pos += 1;
        let next_offset = parse_f64(tail.get(pos)?)?;
        pos += 1;
        let mut leader_override = [None, None];
        let mut trim_start = None;
        let mut trim_end = None;
        if flag & 0x80 != 0 {
            leader_override[0] = Some(parse_f64(tail.get(pos)?)?);
            pos += 1;
        }
        if flag & 0x100 != 0 {
            leader_override[1] = Some(parse_f64(tail.get(pos)?)?);
            pos += 1;
        }
        if flag & 0x400 != 0 {
            trim_start = Some(parse_f64(tail.get(pos)?)?);
            pos += 1;
        }
        if flag & 0x800 != 0 {
            trim_end = Some(parse_f64(tail.get(pos)?)?);
            pos += 1;
        }
        records.push(AxisRecord { flag, next_offset, leader_override, trim_start, trim_end });
    }
    let len = tail.len();
    let (default_leader, radius) = if len.saturating_sub(pos) >= 6 {
        (
            [
                parse_f64(tail.get(len - 5)?)?,
                parse_f64(tail.get(len - 4)?)?,
            ],
            parse_f64(tail.get(len - 3)?)?,
        )
    } else if len.saturating_sub(pos) == 5 {
        let l0 = parse_f64(tail.get(len - 4)?)?;
        ( [l0, l0], parse_f64(tail.get(len - 3)?)? )
    } else {
        ([40.0, 40.0], 4.0)
    };
    let hide_all_text = tail
        .last()
        .and_then(|s| s.parse::<u16>().ok())
        .is_some_and(|f| f & 1 == 0);
    let labels = fields
        .named_fields
        .iter()
        .filter(|(name, _)| {
            !name.is_empty()
                && !name.starts_with("T20")
                && !name.starts_with("TDBX")
                && !name.contains("排列")
        })
        .map(|(name, _)| name.clone())
        .collect();
    Some(ParsedAxis {
        p1: main.p1,
        p2: main.p2,
        bulge,
        global_flags: main.global_flags,
        default_leader,
        radius,
        labels,
        records,
        hide_all_text,
    })
}

/// 计算整个轴号组的圆圈、文字与引线（坐标、半径、文字高均 mm）。
fn build_layout(a: &ParsedAxis, scale: f64) -> AxisLabelLayout {
    let mut out = AxisLabelLayout::default();
    let (dx, dy) = (a.p2.0 - a.p1.0, a.p2.1 - a.p1.1);
    let len = (dx * dx + dy * dy).sqrt();
    if len <= 1e-9 {
        return out;
    }
    let dir = (dx / len, dy / len);
    // 基轴切线顺时针法线；记录间距沿它累计（逆 GetAxis 的 Offset）。
    let normal = (dy / len, -dx / len);
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 100.0 };
    let radius = a.radius.abs() * scale;
    let height = radius;
    let default_leader = [
        a.default_leader[0].abs() * scale,
        a.default_leader[1].abs() * scale,
    ];
    let hide_side = |side: usize, rec: &AxisRecord| -> bool {
        let global_bit = if side == 0 { 0x4 } else { 0x8 };
        let rec_bit = if side == 0 { 0x2 } else { 0x4 };
        (a.global_flags & global_bit) != 0 || (rec.flag & rec_bit) != 0
    };
    let _ = a.bulge; // 直轴为主；弧轴（bulge≠0）按弦线近似，避免完全丢失。

    let mut offset = 0.0;
    for (i, rec) in a.records.iter().enumerate() {
        let mut start = (
            a.p1.0 + normal.0 * offset,
            a.p1.1 + normal.1 * offset,
        );
        let mut end = (
            a.p2.0 + normal.0 * offset,
            a.p2.1 + normal.1 * offset,
        );
        if let Some(t) = rec.trim_start {
            let t = t * scale;
            start.0 += dir.0 * t;
            start.1 += dir.1 * t;
        }
        if let Some(t) = rec.trim_end {
            let t = t * scale;
            end.0 -= dir.0 * t;
            end.1 -= dir.1 * t;
        }
        let label = a.labels.get(i).cloned().unwrap_or_default();
        for (side, &default_len) in default_leader.iter().enumerate() {
            if hide_side(side, rec) {
                continue;
            }
            let base = if side == 0 { start } else { end };
            let outward = if side == 0 { (-dir.0, -dir.1) } else { dir };
            let leader_len = rec.leader_override[side]
                .map(|v| v.abs() * scale)
                .unwrap_or(default_len);
            let edge = (
                base.0 + outward.0 * leader_len,
                base.1 + outward.1 * leader_len,
            );
            let center = (
                edge.0 + outward.0 * radius,
                edge.1 + outward.1 * radius,
            );
            if leader_len > 1e-9 {
                out.leaders.push((base.0, base.1, 0.0, edge.0, edge.1, 0.0));
            }
            out.circles.push((center.0, center.1, 0.0, radius));
            if !a.hide_all_text && !label.is_empty() {
                out.texts.push(AxisLabelText { text: label.clone(), x: center.0, y: center.1, height });
            }
        }
        offset += rec.next_offset;
    }
    out
}

/// 计算轴号组布局；解析失败时返回 None（调用方退回旧提取逻辑）。
pub(super) fn layout(raw_data: &[u8], handle_bits: i64, e_scale: f64) -> Option<AxisLabelLayout> {
    let fields = parse_tianzheng_fields_v9(raw_data, handle_bits)?;
    let main = axis_main(raw_data)?;
    let parsed = parse_axis_fields(&fields, &main)?;
    let out = build_layout(&parsed, e_scale);
    // 锚定的起终点若是误读（退化线段/空记录），布局为空：返回 None 让调用方回退到
    // 旧的 extract_axis_circles_v8 + read_tdb_text_full，避免轴号/引线整体消失。
    if out.circles.is_empty() && out.texts.is_empty() {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(flag: u16, offset: f64) -> AxisRecord {
        AxisRecord { flag, next_offset: offset, ..Default::default() }
    }

    #[test]
    fn axis_layout_places_bubbles_outward_with_leaders() {
        // 水平轴线 (0,0)->(0,1000)：记录间距沿顺时针法线 (+X) 累计。
        let mut a = ParsedAxis::default();
        a.p1 = (0.0, 0.0);
        a.p2 = (0.0, 1000.0);
        a.default_leader = [40.0, 40.0];
        a.radius = 4.0;
        a.labels = vec!["1".into(), "2".into()];
        a.records = vec![rec(0, 3900.0), rec(0, 0.0)];
        let layout = build_layout(&a, 100.0);
        // 两条轴线 x=0 和 x=3900；每条两端各一个轴号（起点下方、终点上方）。
        assert_eq!(layout.circles.len(), 4);
        let radius = 400.0;
        let leader = 4000.0;
        // 第一条轴线起点侧：圆心在起点沿 -dir 外移 leader+radius。
        assert!(layout.circles.iter().any(|c| (c.0 - 0.0).abs() < 1e-6 && (c.1 + (leader + radius)).abs() < 1e-6 && (c.3 - radius).abs() < 1e-6));
        // 第二条轴线起点侧：x 累计 +3900。
        assert!(layout.circles.iter().any(|c| (c.0 - 3900.0).abs() < 1e-6 && (c.1 + (leader + radius)).abs() < 1e-6));
        // 引线从轴线端点到圆圈边缘（长度 leader）。
        assert_eq!(layout.leaders.len(), 4);
        assert!(layout.leaders.iter().any(|s| s.0.abs() < 1e-6 && s.1.abs() < 1e-6 && s.3.abs() < 1e-6 && (s.4 + leader).abs() < 1e-6));
        // 文字居中于圆心。
        assert_eq!(layout.texts.len(), 4);
        assert!(layout.texts.iter().all(|t| layout.circles.iter().any(|c| (t.x - c.0).abs() < 1e-6 && (t.y - c.1).abs() < 1e-6)));
    }

    #[test]
    fn axis_layout_respects_hidden_sides_and_leader_override() {
        let mut a = ParsedAxis::default();
        a.p1 = (0.0, 0.0);
        a.p2 = (100.0, 0.0);
        a.default_leader = [20.0, 30.0];
        a.radius = 4.0;
        a.labels = vec!["A".into()];
        let mut r = rec(0x2 | 0x80, 0.0); // 隐藏起点侧；起点侧引线覆盖为 0
        r.leader_override[0] = Some(0.0);
        a.records = vec![r];
        let layout = build_layout(&a, 100.0);
        // 起点侧被隐藏，只剩末端侧；引线 30*100=3000、半径 400。
        assert_eq!(layout.circles.len(), 1);
        assert!((layout.circles[0].0 - (100.0 + 3400.0)).abs() < 1e-6);
        // 覆盖值 0 不画引线，但被隐藏的起点侧不出现；末端默认引线画一条。
        assert_eq!(layout.leaders.len(), 1);
    }

    #[test]
    fn axis_layout_hides_both_sides_from_global_flags() {
        let mut a = ParsedAxis::default();
        a.p1 = (0.0, 0.0);
        a.p2 = (100.0, 0.0);
        a.default_leader = [20.0, 20.0];
        a.radius = 4.0;
        a.labels = vec!["1".into()];
        a.records = vec![rec(0, 0.0)];
        a.global_flags = 0x4 | 0x8;
        let layout = build_layout(&a, 100.0);
        assert!(layout.circles.is_empty());
        assert!(layout.leaders.is_empty());
        assert!(layout.texts.is_empty());
    }

    #[test]
    fn axis_layout_zero_leader_override_still_places_bubble_at_radius() {
        let mut a = ParsedAxis::default();
        a.p1 = (0.0, 0.0);
        a.p2 = (0.0, 1000.0);
        a.default_leader = [20.0, 20.0];
        a.radius = 4.0;
        a.labels = vec!["1".into()];
        let mut r = rec(0x80, 0.0);
        r.leader_override[0] = Some(0.0);
        a.records = vec![r];
        let layout = build_layout(&a, 100.0);
        // 起点侧引线 0：圆心仅在起点外 1 个半径处，且无引线；末端侧默认 2000+400。
        assert!(layout.circles.iter().any(|c| (c.0).abs() < 1e-6 && (c.1 + 400.0).abs() < 1e-6));
        assert!(layout.leaders.iter().all(|s| (s.0 - s.3).abs() + (s.1 - s.4).abs() > 1e-6));
    }
}
