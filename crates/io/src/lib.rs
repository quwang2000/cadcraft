//! CADCraft file formats: DXF/DWG read, SVG/SVGZ import, PDF page conversion and SVG/PNG/PDF plotting.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

/// What a DXF file holds that CADCraft doesn't model, kept and written back (#528).
mod dxf_raw;

/// Annotative text, MText and dimensions: AutoCAD's annotation scale contexts.
mod dxf_anno;
/// XCLIP boundaries as SPATIAL_FILTER objects.
mod dxf_clip;
mod dxf_ext;
mod dxf_image;
mod dxf_layer_states;
mod dxf_mleader;
mod dxf_read;
mod dxf_table;
mod dxf_write;
mod dxf_xref;
pub mod pdf;
pub mod pdf_read;
pub mod plotter;
/// System printers as plot devices, through craft-print.
pub mod printers;
/// Raster image files (PNG, JPEG, BMP, TIFF) decoded to pixels.
pub mod raster;
/// 天正轴号组（TCH_AXIS_LABEL）布局。
mod tianzheng_axis;
/// Open → save → reopen comparison and the real-file corpus harness (gaps FF1, FF5).
pub mod roundtrip;
pub mod svg;
mod svg_read;

/// Multilines and their styles (MLINE, MLINESTYLE).
mod dxf_mline;

use cadcraft_doc::read_control::{ReadControl, ReadStage};
use cadcraft_doc::{Drawing, RawTag, Space};
use cadcraft_geom::Bounds2;
use std::path::{Path, PathBuf};

pub use cadcraft_doc::Format;
pub use craft_dxf::Version;
pub use dxf_raw::{ObjectRecord, object_records};
pub use dxf_read::entity_from_groups;
pub use dxf_write::{DWG_MAX_LINETYPE_ELEMENTS, dwg_compat_lost, dwg_notes, entity_groups, entity_sub_record, proxies_lost};
pub use pdf::{PdfOptions, pdf, plot};

/// How a drawing is saved as DXF or DWG.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveOptions {
    /// The file version; `None` saves in the drawing's own version ([`save_version`]).
    pub version: Option<Version>,
    /// Binary instead of ASCII DXF (DXF only; DWG is always binary).
    pub binary: bool,
}

/// The version a drawing is saved in when none is asked for: the version of the file it was
/// read from (`$ACADVER`, the nearest one CADCraft writes), and 2018 for a new drawing.
pub fn save_version(d: &Drawing) -> Version {
    d.header.get("ACADVER").and_then(cadcraft_doc::HVal::as_str).and_then(Version::for_acadver).unwrap_or_default()
}

#[derive(Debug, thiserror::Error)]
pub enum IoError {
    #[error("{0}")]
    Format(String),
    #[error("unsupported file type `{0}`")]
    Unsupported(String),
    /// The read was stopped through its [`ReadControl`] ([`read_controlled`]).
    #[error("the read was cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, IoError>;

/// Restore CADCraft's public diagnostics after the shared byte bridge supplies generic wording.
fn craft_dwg_message(message: &str) -> String {
    message
        .replace("accepted by this bridge", "CADCraft opens")
        .replace("types this bridge can't preserve", "types CADCraft doesn't keep")
        .replace("this bridge writes", "CADCraft writes")
        .replace("accepted for DWG conversion", "CADCraft converts to DWG")
}

fn dwg_error(message: String) -> IoError {
    IoError::Format(craft_dwg_message(&message))
}

/// How a program runs the DWG reader and writer in a child process (`craft_dwg::worker`).
pub mod dwg_worker {
    pub use craft_dwg::{WORKER_ARG, allow_in_process, serve_if_asked, use_own_worker};
    #[cfg(all(not(target_arch = "wasm32"), not(all(target_os = "freebsd", target_arch = "aarch64"))))]
    pub use craft_dwg::{crash_worker_for_test, use_worker};
}

fn ext(name: impl AsRef<Path>) -> String {
    name.as_ref().extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Read a drawing; the format comes from the content (DXF ASCII/binary, DWG) or the name
/// (SVG and gzip-compressed SVGZ).
pub fn read(bytes: &[u8], name: impl AsRef<Path>) -> Result<Drawing> {
    read_source(bytes, name.as_ref()).map(|(d, _)| d)
}

/// [`read`] for a read on another thread (#3830): its stages go to `control`, and once `control`
/// is cancelled it stops at its next check with [`IoError::Cancelled`]. A DXF is checked between
/// sections, every few hundred records and between the passes that put the drawing together; a
/// DWG's conversion can't be stopped once it runs, so it is checked before and after.
pub fn read_controlled(bytes: &[u8], name: impl AsRef<Path>, control: &ReadControl) -> Result<Drawing> {
    read_source_with(bytes, name.as_ref(), control).map(|(d, _)| d)
}

/// [`read`], also returning the DXF rendition a DWG was read through (`None` for other files),
/// which the round-trip harness counts.
pub(crate) fn read_source(bytes: &[u8], name: &Path) -> Result<(Drawing, Option<Vec<u8>>)> {
    read_source_with(bytes, name, &ReadControl::default())
}

#[cfg(test)]
thread_local! {
    /// Tests: cancel the read while its DWG is converted, which can't be stopped from inside.
    pub(crate) static CANCEL_IN_DECODE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// [`read_source`] with a [`ReadControl`] ([`read_controlled`]).
fn read_source_with(bytes: &[u8], name: &Path, control: &ReadControl) -> Result<(Drawing, Option<Vec<u8>>)> {
    let stop = || if control.cancelled() { Err(IoError::Cancelled) } else { Ok(()) };
    stop()?;
    if craft_dwg::is_dwg(bytes) {
        control.stage(ReadStage::ConvertingDwg);
        let decoded = craft_dwg::decode(bytes, craft_dwg::Limits::DEFAULT);
        #[cfg(test)]
        if CANCEL_IN_DECODE.with(std::cell::Cell::get) {
            control.cancel();
        }
        // A cancel that came while the DWG was converted wins over the conversion's own failure.
        stop()?;
        let (dxf, notes) = decoded.map_err(dwg_error)?;
        let mut d = dxf_read::read_with_origin(&dxf, true, control).map_err(|e| match e {
            IoError::Cancelled => IoError::Cancelled,
            e => IoError::Format(format!("{e} (in the DXF converted from this DWG)")),
        })?;
        // As for the other formats below: a cancel after the reader's last check is still a cancel.
        stop()?;
        d.read_notes = notes.into_iter().map(|note| craft_dwg_message(&note)).collect();
        attach_tianzheng(&mut d, bytes);
        return Ok((d, Some(dxf)));
    }
    let d = match (Format::from_path(name), ext(name).as_str()) {
        (Some(Format::Svg | Format::Svgz), _) => svg_read::read(bytes),
        (Some(Format::Dxf), _) => dxf_read::read_with_origin(bytes, false, control),
        (_, e) if bytes.len() > 4 => dxf_read::read_with_origin(bytes, false, control).map_err(|err| match err {
            IoError::Cancelled => IoError::Cancelled,
            _ => IoError::Unsupported(e.to_string()),
        }),
        (_, e) => Err(IoError::Unsupported(e.to_string())),
    }?;
    stop()?;
    Ok((d, None))
}

/// 小写 hex 编码（DXF 310/319 的 binary group 值）。
fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// 小写 hex 解码（DXF 310/319 的 binary group 值）。
fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap_or(0))
        .collect()
}

/// 把修改后的 text 流写回 Tianzheng 的 tags（310 data 的 text_payload 部分），供保存 DWG 用。
///
/// proxy DXF 的 data 310 = payload（对象数据，前 `payload_bits.div_ceil(8)` 字节）+ text_payload
/// （字符串流，其余）。字段名和字符串值都在 text 流里，数值字段在 payload（main 流）里；因此
/// 改字符串字段只需替换 data 310 的 text_payload 部分，payload 和 graphics 保持不变。
/// `new_text` 的末尾按 `new_text_bits` 清零 padding（`ProxyPayload::data` 的做法）。
fn sync_tianzheng_text(tags: &mut Vec<RawTag>, new_text_bits: i64, new_text: &[u8]) -> bool {
    // payload 的 bit 数（group 161，R2004 为 93）。
    let mut payload_bits = 0u32;
    for tag in tags.iter() {
        if tag.code == 161 || tag.code == 93 {
            payload_bits = tag.value.trim().parse().unwrap_or(0);
            break;
        }
    }
    if payload_bits == 0 {
        return false;
    }
    let payload_bytes = (payload_bits as usize).div_ceil(8);

    // 收集 data 310 的前 payload_bytes 字节（payload 部分，保持不变）。
    let mut in_data = false;
    let mut payload: Vec<u8> = Vec::new();
    for tag in tags.iter() {
        if tag.code == 161 || tag.code == 93 {
            in_data = true;
            continue;
        }
        if in_data && (tag.code == 310 || tag.code == 319) {
            payload.extend_from_slice(&hex_decode(&tag.value));
            if payload.len() >= payload_bytes {
                break;
            }
        }
    }
    payload.truncate(payload_bytes);

    // 新 text 流：末尾按精确 bit 数清零 padding。
    let mut text = new_text.to_vec();
    let rem = (new_text_bits.max(0) as usize) % 8;
    if rem != 0 {
        if let Some(last) = text.last_mut() {
            *last &= 0xFF << (8 - rem);
        }
    }

    let mut data = payload;
    data.extend_from_slice(&text);
    let chunks: Vec<RawTag> = data.chunks(127).map(|c| RawTag { code: 310, value: hex_encode(c) }).collect();

    // 重建 tags：更新 text_bits（162 / 96），替换 data 310 段为新的 chunk。
    let mut out: Vec<RawTag> = Vec::with_capacity(tags.len() + chunks.len());
    let mut i = 0;
    while i < tags.len() {
        let code = tags[i].code;
        if code == 162 || code == 96 {
            out.push(RawTag { code, value: new_text_bits.to_string() });
            i += 1;
            continue;
        }
        if code == 161 || code == 93 {
            out.push(tags[i].clone());
            i += 1;
            while i < tags.len() && (tags[i].code == 310 || tags[i].code == 319) {
                i += 1;
            }
            out.extend(chunks.iter().cloned());
            continue;
        }
        out.push(tags[i].clone());
        i += 1;
    }
    *tags = out;
    true
}

/// 修改天正实体的一个字段值，并把改动写回 `raw_data` 和 tags（供保存 DWG 用）。
///
/// 从 `raw_data` 重新提取 text 流 → 解析字符串列表 → 改值 → 重新编码 → 替换回 `raw_data`，
/// 同时把新 text 流同步回 `tags` 的 310（否则保存走 tags 原始值，改动不落盘）。
/// 返回是否成功（实体非天正、无 raw_data、或字段不存在时返回 false）。
pub fn set_tianzheng_field(d: &mut Drawing, handle: cadcraft_doc::Handle, field_name: &str, new_value: &str) -> bool {
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    let raw = match &t.raw_data {
        Some(r) => r.clone(),
        None => return false,
    };
    let text = match craft_dwg::tianzheng::extract_text_stream(&raw, t.handle_bits) {
        Some(t) => t,
        None => return false,
    };
    let strings = craft_dwg::tianzheng::parse_text_strings(&text);
    // 找字段名改值（T20 二进制与 XML 自描述两种格式自动识别）
    let Some(new_strings) = craft_dwg::tianzheng::update_tianzheng_field_strings(&strings, field_name, new_value) else {
        return false;
    };
    let (new_text, new_text_bits) = craft_dwg::tianzheng::encode_text_strings_with_bits(&new_strings);
    let new_raw = match craft_dwg::tianzheng::replace_text_stream(&raw, t.handle_bits, &new_text) {
        Some(r) => r,
        None => return false,
    };
    d.model.modify(handle, |entity| {
        if let EntityKind::Tianzheng(t) = &mut entity.kind {
            t.raw_data = Some(new_raw);
            sync_tianzheng_text(&mut t.tags, new_text_bits, &new_text);
            for (name, value) in &mut t.fields {
                if name == field_name {
                    *value = new_value.to_string();
                }
            }
        }
    });
    true
}

/// 把修改后的 proxy graphics 写回 Tianzheng 的 tags（`160`/`92` 长度 + 紧跟的 `310` 段），供保存 DWG 用。
///
/// proxy DXF 里 graphics 在 AcDbProxyEntity 子类里：`160`（R2010+，i64 长度）或 `92`（更早，
/// i32 长度）后紧跟若干 `310` binary 段，再后是 `162`/`96`（text bit 数）。本函数替换这段
/// graphics，其余（payload/text 的 `161`/`93` + `310`）保持不变。天正 tags 里没有 graphics
/// 长度 group（或其后没有 310 段）时返回 false。
fn sync_tianzheng_graphics(tags: &mut Vec<RawTag>, new_graphics: &[u8]) -> bool {
    let mut out: Vec<RawTag> = Vec::with_capacity(tags.len());
    let mut i = 0;
    let mut replaced = false;
    while i < tags.len() {
        let code = tags[i].code;
        // graphics 长度 group（160 或 92），其后紧跟 310/319 段就是 graphics 数据。
        if !replaced
            && (code == 160 || code == 92)
            && tags.get(i + 1).is_some_and(|t| t.code == 310 || t.code == 319)
        {
            out.push(RawTag { code, value: new_graphics.len().to_string() });
            i += 1;
            while i < tags.len() && (tags[i].code == 310 || tags[i].code == 319) {
                i += 1;
            }
            for c in new_graphics.chunks(127) {
                out.push(RawTag { code: 310, value: hex_encode(c) });
            }
            replaced = true;
            continue;
        }
        out.push(tags[i].clone());
        i += 1;
    }
    if !replaced {
        // 没有 graphics 组（最小实体只有 segments+graphic_data、无 proxy tags）：追加一个新组，
        // 让 set_thickness 等纯几何操作也能落盘。
        out.push(RawTag { code: 160, value: new_graphics.len().to_string() });
        for c in new_graphics.chunks(127) {
            out.push(RawTag { code: 310, value: hex_encode(c) });
        }
    }
    *tags = out;
    true
}

/// 用新 segments 重建 graphic_data 并同步回 tags（[`set_tianzheng_segment`] 与
/// [`move_tianzheng_wall`] 共用）。实体非天正、无 graphic_data、或段数不匹配时返回 false。
fn set_tianzheng_segments(d: &mut Drawing, handle: cadcraft_doc::Handle, new_segments: Vec<(f64, f64, f64, f64, f64, f64)>) -> bool {
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    let Some(new_graphics) = t
        .graphic_data
        .as_deref()
        .and_then(|g| craft_dwg::tianzheng::encode_wall_segments(g, &new_segments))
    else {
        return false;
    };
    let mut synced = false;
    d.model.modify(handle, |entity| {
        if let EntityKind::Tianzheng(t) = &mut entity.kind {
            // 先同步 tags，失败则不更新 geometry（避免内存 segments 与 DXF 保存 tags 不一致）
            if sync_tianzheng_graphics(&mut t.tags, &new_graphics) {
                t.segments = new_segments;
                t.graphic_data = Some(new_graphics);
                synced = true;
            }
        }
    });
    synced
}

/// 保存前把 grips 拖拽等运行时改动的 `segments` 同步回 `graphic_data` + `tags`（落盘走 tags）。
///
/// grips 拖拽只改 `doc::Tianzheng.segments`（渲染用），而保存走 `tags` 里的 proxy 数据；
/// 这里从 segments 重建 graphic_data，与旧值不同才写回，未改的实体不动。
fn sync_tianzheng_segments(d: &mut Drawing) {
    use cadcraft_doc::EntityKind;
    let handles: Vec<cadcraft_doc::Handle> = d
        .model
        .iter()
        .filter(|e| matches!(e.kind, EntityKind::Tianzheng(_)))
        .map(|e| e.handle)
        .collect();
    for h in handles {
        d.model.modify(h, |entity| {
            if let EntityKind::Tianzheng(t) = &mut entity.kind
                && let Some(gd) = &t.graphic_data
                && let Some(new_gd) = craft_dwg::tianzheng::encode_wall_segments(gd, &t.segments)
                && &new_gd != gd
            {
                t.graphic_data = Some(new_gd.clone());
                sync_tianzheng_graphics(&mut t.tags, &new_gd);
            }
        });
    }
}

/// 保存前把 grips 改过的天正圆（柱截面）圆心写回 graphic_data 和 tags（见 [`sync_tianzheng_segments`]）。
fn sync_tianzheng_circles(d: &mut Drawing) {
    use cadcraft_doc::EntityKind;
    let handles: Vec<cadcraft_doc::Handle> = d
        .model
        .iter()
        .filter(|e| matches!(e.kind, EntityKind::Tianzheng(_)))
        .map(|e| e.handle)
        .collect();
    for h in handles {
        d.model.modify(h, |entity| {
            if let EntityKind::Tianzheng(t) = &mut entity.kind
                && let Some(gd) = &t.graphic_data
                && let Some(new_gd) = craft_dwg::tianzheng::encode_circles(gd, &t.circles)
                && &new_gd != gd
            {
                t.graphic_data = Some(new_gd.clone());
                sync_tianzheng_graphics(&mut t.tags, &new_gd);
            }
        });
    }
}

/// 保存前把改过的天正文字插入点与内容写回 graphic_data/tags（`encode_texts`，改 x/y + 内容）。
fn sync_tianzheng_texts(d: &mut Drawing) {
    use cadcraft_doc::EntityKind;
    let handles: Vec<cadcraft_doc::Handle> = d
        .model
        .iter()
        .filter(|e| matches!(e.kind, EntityKind::Tianzheng(_)))
        .map(|e| e.handle)
        .collect();
    for h in handles {
        d.model.modify(h, |entity| {
            if let EntityKind::Tianzheng(t) = &mut entity.kind
                && let Some(gd) = &t.graphic_data
            {
                // 把编辑后的文字内容/插入点写回。texts 是展开后的（符号已替换、多行已拆、上下标
                // 已拆），与 type38 图元一一对应时（单行普通文字）才能回写；数量不一致时
                // encode_texts 返回 None（拒绝错位），内容不落盘。style_id 在 doc 层是样式名
                // （font），无 handle，填 0（encode_texts 不读）。
                let dwg_texts: Vec<craft_dwg::tianzheng::TianzhengText> = t
                    .texts
                    .iter()
                    .map(|t| craft_dwg::tianzheng::TianzhengText {
                        x: t.x,
                        y: t.y,
                        text: t.text.clone(),
                        height: t.height,
                        width_factor: t.width_factor,
                        rotation: t.rotation,
                        alignment: t.alignment,
                        line_spacing: t.line_spacing,
                        style_id: 0,
                    })
                    .collect();
                if let Some(new_gd) = craft_dwg::tianzheng::encode_texts(gd, &dwg_texts)
                    && &new_gd != gd
                {
                    t.graphic_data = Some(new_gd.clone());
                    sync_tianzheng_graphics(&mut t.tags, &new_gd);
                }
            }
        });
    }
}

/// 保存前把改过的天正多边形写回 graphic_data/tags（`encode_polys`，只改顶点）。
fn sync_tianzheng_polys(d: &mut Drawing) {
    use cadcraft_doc::EntityKind;
    let handles: Vec<cadcraft_doc::Handle> = d
        .model
        .iter()
        .filter(|e| matches!(e.kind, EntityKind::Tianzheng(_)))
        .map(|e| e.handle)
        .collect();
    for h in handles {
        d.model.modify(h, |entity| {
            if let EntityKind::Tianzheng(t) = &mut entity.kind
                && let Some(gd) = &t.graphic_data
                && let Some(new_gd) = craft_dwg::tianzheng::encode_polys(gd, &t.polys)
                && &new_gd != gd
            {
                t.graphic_data = Some(new_gd.clone());
                sync_tianzheng_graphics(&mut t.tags, &new_gd);
            }
        });
    }
}

/// 修改天正墙实体的第 `seg_index` 个几何线段，并把改动写回 graphic_data 和 tags（供保存 DWG）。
/// 返回是否成功（实体非天正、无 graphic_data、段索引越界、或段数不匹配时返回 false）。
pub fn set_tianzheng_segment(d: &mut Drawing, handle: cadcraft_doc::Handle, seg_index: usize, seg: (f64, f64, f64, f64, f64, f64)) -> bool {
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    if seg_index >= t.segments.len() {
        return false;
    }
    let mut segs = t.segments.clone();
    segs[seg_index] = seg;
    set_tianzheng_segments(d, handle, segs)
}

/// 平移天正墙实体的第 `seg_index` 段（起点和终点都加 `(dx, dy, dz)`），见 [`set_tianzheng_segment`]。
pub fn move_tianzheng_segment(d: &mut Drawing, handle: cadcraft_doc::Handle, seg_index: usize, dx: f64, dy: f64, dz: f64) -> bool {
    use cadcraft_doc::EntityKind;
    let seg = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.segments.get(seg_index).copied(),
        _ => None,
    };
    let Some(seg) = seg else { return false };
    set_tianzheng_segment(d, handle, seg_index, (seg.0 + dx, seg.1 + dy, seg.2 + dz, seg.3 + dx, seg.4 + dy, seg.5 + dz))
}

/// 平移天正墙实体的整面墙（所有段都加 `(dx, dy, dz)`）。
pub fn move_tianzheng_wall(d: &mut Drawing, handle: cadcraft_doc::Handle, dx: f64, dy: f64, dz: f64) -> bool {
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    if t.segments.is_empty() {
        return false;
    }
    let segs = t
        .segments
        .iter()
        .map(|s| (s.0 + dx, s.1 + dy, s.2 + dz, s.3 + dx, s.4 + dy, s.5 + dz))
        .collect();
    set_tianzheng_segments(d, handle, segs)
}

/// 平移天正实体的**全部几何**（墙段/圆/多边形/文字/箭头尖端），供 agent 统一 `move`。
/// 保存时 `sync_tianzheng_segments` + `sync_tianzheng_circles` 把 segments/circles 写回
/// graphic_data/tags（texts/polys 回写待补）。返回是否成功（实体非天正、无任何几何时 false）。
pub fn move_tianzheng_entity(d: &mut Drawing, handle: cadcraft_doc::Handle, dx: f64, dy: f64, dz: f64) -> bool {
    // 先试真正格式（V9，坐标在 raw_data 的 text 流加密字段）：translate_coord_strings 平移所有
    // 坐标字段（对所有天正实体通用），完整覆盖墙/柱/门窗/文字/标注/符号。
    if move_tianzheng_wall_v9(d, handle, dx, dy) {
        return true;
    }
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    if t.segments.is_empty() && t.circles.is_empty() && t.polys.is_empty() && t.texts.is_empty() {
        return false;
    }
    let segs: Vec<_> = t.segments.iter().map(|s| (s.0 + dx, s.1 + dy, s.2 + dz, s.3 + dx, s.4 + dy, s.5 + dz)).collect();
    let circles: Vec<_> = t.circles.iter().map(|&(x, y, z, r)| (x + dx, y + dy, z + dz, r)).collect();
    let texts: Vec<_> = t.texts.iter().map(|t| cadcraft_doc::TianzhengText { x: t.x + dx, y: t.y + dy, ..t.clone() }).collect();
    let polys: Vec<_> = t.polys.iter().map(|p| p.iter().map(|&(x, y, z)| (x + dx, y + dy, z + dz)).collect()).collect();
    let arrow_tips: Vec<_> = t.arrow_tips.iter().map(|&(x, y, dx, dy)| (x + dx, y + dy, dx, dy)).collect();
    let dimension2: Vec<_> = t.dimension2.iter().map(|&(x1, y1, x2, y2)| (x1 + dx, y1 + dy, x2 + dx, y2 + dy)).collect();
    d.model.modify(handle, |entity| {
        if let EntityKind::Tianzheng(t) = &mut entity.kind {
            t.segments = segs;
            t.circles = circles;
            t.texts = texts;
            t.polys = polys;
            t.arrow_tips = arrow_tips;
            t.dimension2 = dimension2;
        }
    });
    true
}

/// 平移**真正天正格式（V9）**墙的坐标（改 text 流加密字段里的「大数」坐标，写回 raw_data）。
///
/// 与 [`move_tianzheng_wall`]（报存格式，改 proxy graphics 的 segments）互补：真正格式的几何
/// 坐标在 raw_data 的 text 流加密字段里（`mm × 2^36` 大数，Base-26 偏移 0xD0）。本函数用
/// [`craft_dwg::tianzheng::translate_coord_strings`] 把所有坐标字段平移 `(dx, dy)`，再写回
/// text 流、同步 proxy tags（保存 DWG 用）。返回是否成功（实体非天正、无 raw_data、或无坐标
/// 字段时返回 false）。
pub fn move_tianzheng_wall_v9(d: &mut Drawing, handle: cadcraft_doc::Handle, dx: f64, dy: f64) -> bool {
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    let raw = match &t.raw_data {
        Some(r) => r.clone(),
        None => return false,
    };
    let text = match craft_dwg::tianzheng::extract_text_stream(&raw, t.handle_bits) {
        Some(t) => t,
        None => return false,
    };
    let strings = craft_dwg::tianzheng::parse_text_strings(&text);
    let Some(new_strings) = craft_dwg::tianzheng::translate_coord_strings(&strings, dx, dy) else {
        return false;
    };
    let (new_text, new_text_bits) = craft_dwg::tianzheng::encode_text_strings_with_bits(&new_strings);
    let new_raw = match craft_dwg::tianzheng::replace_text_stream(&raw, t.handle_bits, &new_text) {
        Some(r) => r,
        None => return false,
    };
    d.model.modify(handle, |entity| {
        if let EntityKind::Tianzheng(t) = &mut entity.kind {
            t.raw_data = Some(new_raw);
            sync_tianzheng_text(&mut t.tags, new_text_bits, &new_text);
        }
    });
    true
}

/// 改**真正天正格式（V9）**墙的第 `seg_index` 段坐标（改 text 流加密字段里该段的 (Y1,X1,Y2,X2)，
/// 写回 raw_data）。
///
/// 与 [`move_tianzheng_wall_v9`]（整墙平移）互补：本函数只改单段。真正格式的墙几何坐标在
/// raw_data 的 text 流加密字段里（`mm × 2^36` 大数），按 (Y1,X1,Y2,X2) 顺序每 4 个一段。用
/// [`craft_dwg::tianzheng::set_segment_strings`] 定位并改写第 `seg_index` 段。返回是否成功
/// （实体非天正、无 raw_data、段索引越界、或无坐标字段时返回 false）。
pub fn set_tianzheng_segment_v9(
    d: &mut Drawing,
    handle: cadcraft_doc::Handle,
    seg_index: usize,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> bool {
    use cadcraft_doc::EntityKind;
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    let raw = match &t.raw_data {
        Some(r) => r.clone(),
        None => return false,
    };
    let text = match craft_dwg::tianzheng::extract_text_stream(&raw, t.handle_bits) {
        Some(t) => t,
        None => return false,
    };
    let strings = craft_dwg::tianzheng::parse_text_strings(&text);
    let Some(new_strings) = craft_dwg::tianzheng::set_segment_strings(&strings, seg_index, x1, y1, x2, y2) else {
        return false;
    };
    let (new_text, new_text_bits) = craft_dwg::tianzheng::encode_text_strings_with_bits(&new_strings);
    let new_raw = match craft_dwg::tianzheng::replace_text_stream(&raw, t.handle_bits, &new_text) {
        Some(r) => r,
        None => return false,
    };
    d.model.modify(handle, |entity| {
        if let EntityKind::Tianzheng(t) = &mut entity.kind {
            t.raw_data = Some(new_raw);
            sync_tianzheng_text(&mut t.tags, new_text_bits, &new_text);
        }
    });
    true
}

/// 改天正墙厚（仅支持**直墙** = 2 段平行双线；拐角/开洞墙返回 false，用 [`set_tianzheng_segment`] 自算）。
///
/// 直墙由两条平行线段（内线 + 外线）表示，间距 = 墙厚。改墙厚时**墙中线不动**，两条线各沿
/// 法线方向移动 `(new_thickness - old_thickness) / 2`。中线 = 两条线段中点的中点，法线 = a 段
/// 方向向量旋转 90°。返回是否成功（实体非天正、非 2 段、或 `new_thickness <= 0` 时返回 false）。
pub fn set_tianzheng_thickness(d: &mut Drawing, handle: cadcraft_doc::Handle, new_thickness: f64) -> bool {
    use cadcraft_doc::EntityKind;
    if new_thickness <= 0.0 {
        return false;
    }
    let t = match d.model.get(handle).map(|e| &e.kind) {
        Some(EntityKind::Tianzheng(t)) => t.clone(),
        _ => return false,
    };
    if t.segments.len() != 2 {
        return false;
    }
    let (a, b) = (t.segments[0], t.segments[1]);
    // a 段方向单位向量。
    let (ax, ay) = (a.3 - a.0, a.4 - a.1);
    let len = (ax * ax + ay * ay).sqrt();
    if len < 1e-6 {
        return false;
    }
    let (ux, uy) = (ax / len, ay / len);
    // 法线 = 方向旋转 +90°。
    let (nx, ny) = (-uy, ux);
    // 两段的中点。
    let (max, may) = ((a.0 + a.3) / 2.0, (a.1 + a.4) / 2.0);
    let (mbx, mby) = ((b.0 + b.3) / 2.0, (b.1 + b.4) / 2.0);
    // 有符号旧墙厚（a 中点沿法线到 b 中点的距离）。
    let old_t = (mbx - max) * nx + (mby - may) * ny;
    if old_t.abs() < 1e-6 {
        return false;
    }
    // 中线（a 端中点）。
    let (cx, cy) = (max + nx * old_t / 2.0, may + ny * old_t / 2.0);
    let half = new_thickness / 2.0;
    let new_a = (a.0 + cx - nx * half - max, a.1 + cy - ny * half - may, a.2, a.3 + cx - nx * half - max, a.4 + cy - ny * half - may, a.5);
    let new_b = (b.0 + cx + nx * half - mbx, b.1 + cy + ny * half - mby, b.2, b.3 + cx + nx * half - mbx, b.4 + cy + ny * half - mby, b.5);
    set_tianzheng_segments(d, handle, vec![new_a, new_b])
}

/// 改天正墙几何的 JSON 分发入口（供 engine 的 `properties.set` 通过 `tianzhengGeometry` 参数调用）。
///
/// `op` 支持的操作：
/// - `{"op": "moveWall", "dx": f64, "dy": f64, "dz": f64}` → [`move_tianzheng_wall`]
/// - `{"op": "moveSegment", "index": usize, "dx": f64, "dy": f64, "dz": f64}` → [`move_tianzheng_segment`]
/// - `{"op": "setSegment", "index": usize, "x1": f64, "y1": f64, "z1": f64, "x2": f64, "y2": f64, "z2": f64}` → [`set_tianzheng_segment`]
/// - `{"op": "setThickness", "thickness": f64}` → [`set_tianzheng_thickness`]（仅直墙 = 2 段）
///
/// 返回是否成功（未知 op、缺参数、或底层失败时返回 false）。
pub fn set_tianzheng_geometry(d: &mut Drawing, handle: cadcraft_doc::Handle, op: &serde_json::Value) -> bool {
    let f = |v: &serde_json::Value| v.as_f64().filter(|x| x.is_finite());
    match op.get("op").and_then(|v| v.as_str()) {
        Some("moveWall") => {
            let dx = f(&op["dx"]).unwrap_or(0.0);
            let dy = f(&op["dy"]).unwrap_or(0.0);
            let dz = f(&op["dz"]).unwrap_or(0.0);
            // 先试真正格式（V9，坐标在 text 流加密字段）；失败再退回报存格式（proxy graphics segments）
            if move_tianzheng_wall_v9(d, handle, dx, dy) {
                true
            } else {
                move_tianzheng_wall(d, handle, dx, dy, dz)
            }
        }
        Some("moveSegment") => {
            let Some(index) = op.get("index").and_then(|v| v.as_u64()) else { return false };
            let dx = f(&op["dx"]).unwrap_or(0.0);
            let dy = f(&op["dy"]).unwrap_or(0.0);
            let dz = f(&op["dz"]).unwrap_or(0.0);
            move_tianzheng_segment(d, handle, index as usize, dx, dy, dz)
        }
        Some("setSegment") => {
            let Some(index) = op.get("index").and_then(|v| v.as_u64()) else { return false };
            let coords = ["x1", "y1", "z1", "x2", "y2", "z2"].map(|k| f(&op[k]));
            let [Some(x1), Some(y1), Some(z1), Some(x2), Some(y2), Some(z2)] = coords else { return false };
            // 先试真正格式（V9，坐标在 text 流加密字段）；失败再退回报存格式（proxy graphics segments）
            if set_tianzheng_segment_v9(d, handle, index as usize, x1, y1, x2, y2) {
                true
            } else {
                set_tianzheng_segment(d, handle, index as usize, (x1, y1, z1, x2, y2, z2))
            }
        }
        Some("setThickness") => {
            let Some(thickness) = f(&op["thickness"]) else { return false };
            set_tianzheng_thickness(d, handle, thickness)
        }
        Some("move") => {
            // 统一 move：平移天正实体全部几何（墙段/圆/多边形/文字/箭头）。
            let dx = f(&op["dx"]).unwrap_or(0.0);
            let dy = f(&op["dy"]).unwrap_or(0.0);
            let dz = f(&op["dz"]).unwrap_or(0.0);
            move_tianzheng_entity(d, handle, dx, dy, dz)
        }
        _ => false,
    }
}

/// 把含上下标控制码（`^U`上标/`^L`下标）的单行天正文字拆成多个 `TianzhengText`：
/// 上标/下标用 0.5 字高 + 基线偏移，x 位置按估算宽度累计（中文 1.0、英文/数字 0.6 字高）。
fn expand_superscript(out: &mut Vec<cadcraft_doc::TianzhengText>, t: &cadcraft_doc::TianzhengText, text: &str) {
    let parts = craft_dwg::tianzheng::parse_superscript(text);
    if parts.len() <= 1 {
        out.push(cadcraft_doc::TianzhengText { text: text.to_string(), ..t.clone() });
        return;
    }
    let mut x = t.x;
    for (pt, scale, dy) in parts {
        let h = t.height * scale;
        let y = t.y + t.height * dy;
        let w = pt.chars().map(|c| if c.is_ascii() { h * 0.6 } else { h }).sum::<f64>() * t.width_factor;
        out.push(cadcraft_doc::TianzhengText {
            x,
            y,
            text: pt,
            height: h,
            width_factor: t.width_factor,
            rotation: t.rotation,
            alignment: t.alignment,
            line_spacing: t.line_spacing,
            page_width: t.page_width,
            font: t.font.clone(),
        });
        x += w;
    }
}

/// 打开 DWG 后，把天正自定义实体（`TCH_*`）从 `Unknown` 解析成 `Tianzheng` 实体（含字段名和值）。
fn attach_tianzheng(d: &mut Drawing, dwg_bytes: &[u8]) {
    let entities = match craft_dwg::tianzheng::read_tianzheng(dwg_bytes) {
        Ok(e) => e,
        Err(_) => return,
    };
    // STYLE 表（样式名 → 字体名 + 字高比例），用于天正文字字体映射。
    let text_styles = craft_dwg::tianzheng::read_text_styles(dwg_bytes);
    // 收集所有墙的中心线 + 墙厚，全局展开双线 + 拐角对齐（外角延长），
    // 避免每段墙独立展开导致拐角端点不交汇。
    let mut wall_centerlines: Vec<(u64, (f64, f64, f64, f64, f64, f64))> = Vec::new();
    for e in &entities {
        if e.dxf_class == "TCH_WALL" {
            for c in craft_dwg::tianzheng::extract_wall_centerlines_v8(&e.raw_data, e.handle_bits) {
                wall_centerlines.push((e.handle, c));
            }
        }
    }
    let all_cl: Vec<(f64, f64, f64, f64, f64, f64)> =
        wall_centerlines.iter().map(|(_, c)| *c).collect();
    let aligned = craft_dwg::tianzheng::expand_wall_double_lines(&all_cl);
    let mut wall_segs: std::collections::HashMap<u64, Vec<(f64, f64, f64, f64, f64, f64)>> =
        std::collections::HashMap::new();
    for (i, (h, _)) in wall_centerlines.iter().enumerate() {
        wall_segs.entry(*h).or_default().push(aligned[i * 2]);
        wall_segs.entry(*h).or_default().push(aligned[i * 2 + 1]);
    }
    for e in entities {
        // 图元比例（出图比例 1:N 的 N）随实体而异，存每个实体 fixed_fields[1]；字高/符号/引线
        // 的「图纸单位 × 图元比例 = mm」。TDbConfig 的「当前比例」（read_dbconfig_pscale）是全局
        // 默认值（常为 100），与本实体无关——用它会把 1:50 的标高/索引图名/做法引注放大一倍。
        let e_scale = craft_dwg::tianzheng::read_entity_scale(&e.raw_data, e.handle_bits);
        // 轴号组：圆圈与标签共用同一套基于轴线起终点法线的布局。
        let axis_layout = if e.dxf_class == "TCH_AXIS_LABEL" {
            tianzheng_axis::layout(&e.raw_data, e.handle_bits, e_scale)
        } else {
            None
        };
        // 字体映射：实体类名 → 样式名（tail[0] 样式ID 是悬空 handle，保存时被重编号，改用类名语义）。
        let style_name = craft_dwg::tianzheng::tianzheng_style_name(&e.dxf_class);
        let style_font = text_styles
            .get(style_name)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| style_name.to_string());
        let fields = craft_dwg::tianzheng::extract_text_stream(&e.raw_data, e.handle_bits)
            .map(|text| {
                let mut f = craft_dwg::tianzheng::parse_tianzheng_fields(&text);
                // 真正天正格式（V9）的中文语义字段（如「门窗用途」=「乙级防火门」）：
                // 旧 parse_tianzheng_fields 只认 T20/XML，对它们返回空，这里补 V9 解析。
                if f.is_empty() {
                    if let Some(v9) =
                        craft_dwg::tianzheng::parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits)
                    {
                        f = v9.named_fields;
                    }
                }
                // 过滤掉纯标志字段名（value 为空）：标高/符号类的 named_fields 是
                // `[("标高注释在右侧",""), ("0&589.70","")]`——「标高注释在右侧」是布尔标志名、
                // 「0&589.70」是标高文字（内容在 name、value 空，已由 read_tdb_text_full 单独
                // 提取进 texts）。这些不是语义 (name,value) 字段，不应进属性面板。
                f.retain(|(_, v)| !v.is_empty());
                f
            })
            .unwrap_or_default();
        // 墙几何：报存格式在 proxy graphics 类型 6 图元；真正格式在 text 流大数（V9 字段）；
        // V8 格式（大通湖等，version<16 明文路径）在 main 流 BD double（起点/终点 Point3d）。
        let mut segments = craft_dwg::tianzheng::extract_wall_segments(&e.graphic_data);
        if segments.is_empty() {
            if let Some(f) =
                craft_dwg::tianzheng::parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits)
            {
                segments = f.wall_segments_mm();
            }
        }
        if segments.is_empty() && e.dxf_class == "TCH_WALL" {
            // V8 墙：中心线在 main 流（明文 BD double，流序 Y,Z,X，绝对坐标 mm），
            // 双线已由上面的 expand_wall_double_lines 全局展开 + 拐角对齐。
            segments = wall_segs.get(&e.handle).cloned().unwrap_or_default();
        }
        // 门窗开口（V8 真正格式）：墙上的开口符号（4 条轮廓线段，非填充），宽 tail[1]、厚度=墙厚。
        if e.dxf_class == "TCH_OPENING" {
            segments = craft_dwg::tianzheng::extract_opening_segments_v8(&e.raw_data, e.handle_bits);
        }
        // TCH_SHEET 表格边框线：表位置 + 真实列宽累计（与 extract_text_v9 的表格文字布局一致，
        // 复用 tianzheng::sheet_grid）。画外框矩形 + 列/行分隔线（列分隔线 x = 列左边界累计、
        // 行分隔线 y = 行上边界）。精确分隔线位置（TDividerStyle double@+0x10）静态不可得，
        // 用 Frida 实测列宽/行高近似（门窗/砂浆两套，未知表回退固定网格）。
        if e.dxf_class == "TCH_SHEET" {
            // 表格不是墙：wall_segments_mm 对 TCH_SHEET 会读到垃圾坐标（把字段当墙段），清空。
            segments.clear();
            if let Some((x0, y0, _)) = craft_dwg::tianzheng::extract_sheet_position(&e.raw_data, e.handle_bits) {
                let (col_ws, row_h) = craft_dwg::tianzheng::sheet_grid(x0);
                let cols = col_ws.len();
                let cells = craft_dwg::tianzheng::parse_tianzheng_fields_v9(&e.raw_data, e.handle_bits)
                    .map(|f| f.named_fields.iter().filter(|(n, _)| !n.is_empty() && !n.starts_with("T20") && !n.starts_with("TDBX")).count())
                    .unwrap_or(0);
                let rows = cells.div_ceil(cols).max(1);
                let x1 = x0 + col_ws.iter().sum::<f64>();
                let y1 = y0 - rows as f64 * row_h;
                // 外框矩形（上右下左）
                segments.push((x0, y0, 0.0, x1, y0, 0.0));
                segments.push((x1, y0, 0.0, x1, y1, 0.0));
                segments.push((x1, y1, 0.0, x0, y1, 0.0));
                segments.push((x0, y1, 0.0, x0, y0, 0.0));
                // 列分隔线（竖）：x = 列左边界累计（x0 + Σ(colW[0..c])），与文字列中心对齐
                let mut acc = 0.0;
                for c in 1..cols {
                    acc += col_ws[c - 1];
                    let x = x0 + acc;
                    segments.push((x, y0, 0.0, x, y1, 0.0));
                }
                // 行分隔线（横）：y = 行上边界（y0 - r*row_h），与文字行中心对齐
                for r in 1..rows {
                    let y = y0 - r as f64 * row_h;
                    segments.push((x0, y, 0.0, x1, y, 0.0));
                }
            }
        }
        // 天正圆（类型 2）与填充多边形（类型 9）。
        let mut circles = craft_dwg::tianzheng::extract_circles(&e.graphic_data);
        let mut polys = craft_dwg::tianzheng::extract_polys(&e.graphic_data);
        // V8（真正格式 graphic_data 空）：轴号组圆圈（每条轴线两侧的轴号）+ 引线，
        // 圆心/引线端点按 GetLabelCenter / GetLeaderLen 逆算（圆圈在轴线延长线上）。
        if e.dxf_class == "TCH_AXIS_LABEL" {
            if let Some(layout) = &axis_layout {
                circles = layout.circles.clone();
                segments.extend(layout.leaders.iter().copied());
            } else if circles.is_empty() {
                circles.extend(craft_dwg::tianzheng::extract_axis_circles_v8(&e.raw_data, e.handle_bits));
            }
        }
        if polys.is_empty() && e.dxf_class == "TCH_COLUMN" {
            if let Some(p) = craft_dwg::tianzheng::extract_column_poly_v8(&e.raw_data, e.handle_bits)
            {
                polys.push(p);
            }
        }
        // 楼面类轮廓线（散水/坡道/板/踏步，V8 真正格式）：散水/板=内边缘+外边缘两条矩形环，
        // 台阶/坡道=参数化矩形（踏步数/坡道长度等），渲染成轮廓线（segments）不填充。
        if matches!(e.dxf_class.as_str(), "TCH_APRON" | "TCH_SLAB") {
            if let Some(ss) = craft_dwg::tianzheng::extract_floor_poly_v8(&e.raw_data, e.handle_bits)
            {
                segments.extend(ss);
            }
        }
        if matches!(e.dxf_class.as_str(), "TCH_STEP" | "TCH_ASCENT") {
            segments.extend(craft_dwg::tianzheng::extract_step_ascent_v8(
                &e.raw_data,
                e.handle_bits,
                &e.dxf_class,
            ));
        }
        // 尺寸标注箭头尖端（类型 6 零长度点，报存格式）。
        let mut arrow_tips = craft_dwg::tianzheng::extract_arrow_tips(&e.graphic_data);
        // 天正文字（标注/轴号/标高等，类型 38 图元）。type 38 的 height 已是 mm，不再乘比例。
        let mut from_type38 = true;
        let mut texts: Vec<cadcraft_doc::TianzhengText> = craft_dwg::tianzheng::extract_text_entities(&e.graphic_data)
            .into_iter()
            .map(|t| cadcraft_doc::TianzhengText { x: t.x, y: t.y, text: t.text, height: t.height, width_factor: t.width_factor, rotation: t.rotation, alignment: t.alignment, line_spacing: t.line_spacing, page_width: 0.0, font: style_font.clone() })
            .collect();
        // 真正格式（graphic_data 无 type 38）：文字在 text 流（内容 named_fields + 坐标 fixed），补提取。
        if texts.is_empty() {
            from_type38 = false;
            texts = craft_dwg::tianzheng::TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                .as_mut()
                .map(|r| r.read_tdb_text_full(&e.dxf_class))
                .unwrap_or_default()
                .into_iter()
                .map(|t| {
                    // _TCH XData[0]（组码 0x410 第一个 double）是「STYLE 字高比例」（GetStyleParam2
                    // 逆向：STYLE 字高 = 比例 × 实体字高，只用于标题/上下标 part，普通正文不乘）。
                    // extract_text_v9 暂不区分标题/正文，故这里不乘（避免把正文也缩放）。
                    cadcraft_doc::TianzhengText { x: t.position.0, y: t.position.1, text: t.content, height: t.height, width_factor: 1.0, rotation: t.rotation, alignment: t.alignment, line_spacing: t.line_spacing, page_width: t.page_width, font: style_font.clone() }
                })
                .collect();
        }
        // 上标/下标文字（height=0 表示继承主文字）继承同实体主文字高度，否则渲染为 0 不可见。
        let inherit = texts.iter().map(|t| t.height).fold(297.5_f64, f64::max);
        for t in &mut texts {
            if t.height <= 0.0 {
                t.height = inherit;
            }
            // 字段流（V9）的 height/行距 是「图纸单位」，×图元比例(e_scale) 才是 mm。
            // type 38 报存文字的 height 已是 mm，不乘。TCH_SHEET 表格字高=TGridStyle+0x20(图纸单位)，需乘。
            if !from_type38 {
                t.height *= e_scale;
                t.line_spacing *= e_scale;
                t.page_width *= e_scale;
            }
        }
        // 轴号标签：文字与圆圈共用同一布局（两端各一份、居中于圆心，字高=圆圈半径）。
        if !from_type38 && e.dxf_class == "TCH_AXIS_LABEL" {
            if let Some(layout) = &axis_layout {
                texts = layout
                    .texts
                    .iter()
                    .map(|t| cadcraft_doc::TianzhengText {
                        x: t.x,
                        y: t.y,
                        text: t.text.clone(),
                        height: t.height,
                        width_factor: 1.0,
                        rotation: 0.0,
                        alignment: 11,
                        line_spacing: 0.0,
                        page_width: 0.0,
                        font: style_font.clone(),
                    })
                    .collect();
            }
        }
        // 做法引注（TCH_COMPOSING）序列化序是 (X,Y)，extract_position_v9 按 (Y,X) 读 → X/Y 互换，
        // 这里在拆行前互换回 (X,Y)，否则拆行时 y 递减会沿错误的轴（Frida 实测文字块中心
        // PointB=(X,Y)，extract_position_v9 返回 (Y,X)）。
        if e.dxf_class == "TCH_COMPOSING" {
            for t in &mut texts {
                std::mem::swap(&mut t.x, &mut t.y);
            }
        }
        // 特殊符号替换（^1~^9 → U+E000~U+E008）+ 上下标拆分（^U上标/^L下标 → 0.5 字高
        // + 基线偏移，仅单行文字）。多行文本（TDbMText/TCH_MTEXT）保持为一个 TianzhengText，
        // 不按 \r\n 拆成逐行单行文字、也不在 io 层按页宽软换行——拆行与页宽换行是渲染层
        // （MText width）的职责，渲染时自然换行。注意 TCH_COMPOSING（做法引注）文字也含 \n，
        // 但它靠「逐行拆开」生成每行一条横向引线/竖线长度，故仍走旧拆分路径，只对 MTEXT 保留多行。
        let is_mtext = matches!(e.dxf_class.as_str(), "TCH_MTEXT" | "cn:TDbMText");
        let mut expanded: Vec<cadcraft_doc::TianzhengText> = Vec::new();
        for t in texts {
            let text = craft_dwg::tianzheng::replace_tianzheng_symbols(&t.text);
            if is_mtext {
                // 多行文本：保留 \r\n 整段（text 含 \r\n），渲染层按 MText 多行渲染。
                expanded.push(cadcraft_doc::TianzhengText { text, ..t.clone() });
                continue;
            }
            // 非 MTEXT（单行文字，或 TCH_COMPOSING 做法引注按 \n 拆行）：上下标拆分
            // （^U上标/^L下标 → 0.5 字高 + 基线偏移）。非 MTEXT 的 page_width 恒为 0，无页宽软换行。
            let hard_lines: Vec<&str> = text.split('\n').map(|s| s.trim_end_matches('\r')).collect();
            if hard_lines.len() <= 1 {
                expand_superscript(&mut expanded, &t, &text);
            } else {
                let mut y = t.y;
                let step = t.height + t.line_spacing;
                for line in &hard_lines {
                    let lt = cadcraft_doc::TianzhengText {
                        x: t.x,
                        y,
                        text: line.to_string(),
                        height: t.height,
                        width_factor: t.width_factor,
                        rotation: t.rotation,
                        alignment: t.alignment,
                        line_spacing: t.line_spacing,
                        page_width: t.page_width,
                        font: t.font.clone(),
                    };
                    expand_superscript(&mut expanded, &lt, line);
                    y -= step;
                }
            }
        }
        let mut texts = expanded;
        // 做法引注（TCH_COMPOSING）：Frida 实测内存 Point3d 序 (X,Y,Z)，圆点 PointA 在下方、
        // 文字块中心 PointB 在上方，主引线 = 竖线 PointA→PointB。extract_position_v9 读的是
        // PointB（文字块中心），但做法引注序列化序是 (X,Y)（非标高的 Y,X），extract_position_v9
        // 按 (Y,X) 读 → X/Y 互换，这里先互换回 (X,Y)。文字位置 = PointB 即文字块中心，不需要
        // 再 shift（旧代码把 PointB 当圆点再上移 (n-1)·step/2，是上移/下移错乱的根源）。
        let composing_block_h = if e.dxf_class == "TCH_COMPOSING" && !texts.is_empty() {
            let h = texts[0].height;
            let ls = texts[0].line_spacing;
            let step = h + ls;
            let n = texts.len() as f64;
            Some((n - 1.0) * step + h) // 文字块总高（mm），竖线长度近似
        } else {
            None
        };
        let graphic_data = (!e.graphic_data.is_empty()).then(|| e.graphic_data.clone());
        // 标高符号（TCH_ELEVATION）几何：顶点(测量点)、三角形半底宽、基线延伸、引线长度、标志。
        // 顶点 X、Y 都在 main 流（extract_position_v9 已按 (Y,X)→(X,Y) 重排读回，Frida 实测
        // 顶点 = 完整对象 +0x180/+0x188）；三角形半底宽 = config[0x210]（全局三角比例 3.0，
        // 静态默认）；基线延伸=tail[6](flag&4)、引线=+0x1a8(flag&8)（图纸单位，×pscale 成 mm）；
        // 标志=tail[4]（bit0=上/下、bit1=朝左/右）。
        let elevation = if e.dxf_class == "TCH_ELEVATION" {
            craft_dwg::tianzheng::TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                .as_mut()
                .and_then(|r| r.read_tdb_symb_elevation())
                .map(|f| {
                    // extract_position_v9 读的就是「顶点(测量点)」本身（无独立「插入基点」字段），
                    // 故直接取 (vertex.0, vertex.1)，不再加 163.56mm 偏移（该偏移是早期误把
                    // 顶点 X 当「插入基点 Y」与另一张图纸的顶点 Y 相减得到的错误值，已回退）。
                    (
                        f.vertex.0,
                        f.vertex.1,
                        f.base_len * e_scale,
                        f.baseline_len * e_scale,
                        f.leader_len * e_scale,
                        f.flag,
                    )
                })
        } else {
            None
        };
        // 标高文字位置：文字在三角形右侧（named 标志「标高注释在右侧」），偏移到基线末端
        // （斜边右端 + 基线长度）。read_tdb_text 用 extract_position_v9 读的是顶点（测量点）
        // 不是文字位置，故这里显式偏移。逆 GetElev1DrawPt/GetWcsTextPt/GetMinTextBaseLen：
        // 文字位置 = 顶点 + 半底宽 + 文字基线长度（GetMinTextBaseLen = tail[5]），
        // Y = 斜边高度（顶点 ± 半底宽）。
        if let Some((vx, vy, base, baseline, _leader, flag)) = elevation {
            let sy = if (flag & 1) == 0 { 1.0 } else { -1.0 };
            let edge_y = vy + sy * base;
            for t in &mut texts {
                t.x = vx + base + baseline;
                t.y = edge_y;
            }
        }
        // 索引图名/索引指针（TCH_DRAWINGINDEX/TCH_INDEXPOINTER）圆圈几何：圆心 = 插入基点
        // （extract_position_v9），直径 = tail[4]（7.0 图纸单位，×图元比例成 mm）。radius=0 的
        // 特殊索引（TCH_INDEXPOINTER 无圆圈/引线）read_tdb_drawing_index 返回 None，跳过圆圈。
        // 引线布尔 = 样式门控（XData "T20d27"，运行时字段），静态一律 false（见 read_tdb_drawing_index）。
        let drawing_index = if matches!(e.dxf_class.as_str(), "TCH_DRAWINGINDEX" | "TCH_INDEXPOINTER") {
            craft_dwg::tianzheng::TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                .as_mut()
                .and_then(|r| r.read_tdb_drawing_index())
                .map(|f| (f.center.0, f.center.1, f.diameter * e_scale, f.has_leader))
        } else {
            None
        };
        // 做法引注（TCH_COMPOSING）引线几何：逆 ExplodeOrDraw2d@TDbSymbComposing(0x1c348030)：
        //   - 主引线 = 直线 PointA(+0x168 圆点) → PointB(+0x180 文字块中心)，两端点都是运行时
        //     字段、静态读不到。extract_position_v9 读的是圆点 PointA（插入基点），文字块
        //     PointB 在圆点上方。竖线长度用文字块高度近似（composing_leader_len，见上）。
        //   - N 条横向引线（每条做法文字行一条）：每条从文字行左端沿文字基线方向（旋转角，
        //     默认 0=向右 +X）延伸 GetTextBaseLen = tail[5]（运行时字段 +0x1a0，图纸单位）
        //     ×pscale 成 mm。数量 = 文字行数（GetTexts@0x1c36b810 按 '\n' 拆 [this+0x198]）。
        // ⚠️ tail[8]（运行时 +0x1b8）是 GetPageWidth 字段、不是引线腿（旧代码误当「垂直腿」）。
        //   旋转角不序列化（静态读不到），横向引线方向默认「向右」是近似；横向引线逐行对齐
        //   texts（文字块已上移，见 composing_leader_len 的 shift）。
        let composing_leaders = if e.dxf_class == "TCH_COMPOSING" {
            // extract_position_v9 对做法引注读反了（序列化序 X,Y，被按 Y,X 读），互换回 (X,Y)。
            let base = craft_dwg::tianzheng::extract_position_v9(&e.raw_data)
                .map(|(x, y, _)| (y, x));
            let text_base_len = craft_dwg::tianzheng::TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                .as_mut()
                .and_then(|r| r.read_tdb_symb_composing())
                .and_then(|f| f.text_base_len);
            match base {
                Some((bx, by)) => {
                    // (bx, by) = 文字块中心 PointB（互换修正后）。圆点 PointA 在下方。
                    let mut leaders: Vec<Vec<(f64, f64)>> = Vec::new();
                    // 主引线（竖线）：圆点 PointA（下方）→ 文字块中心 PointB。竖线长度用块高近似。
                    if let Some(l) = composing_block_h {
                        leaders.push(vec![(bx, by - l), (bx, by)]);
                    }
                    // N 条横向引线：每条从文字行左端沿基线向右延伸 GetTextBaseLen。
                    if let Some(tbl) = text_base_len {
                        let len = tbl * e_scale;
                        for t in &texts {
                            leaders.push(vec![(t.x, t.y), (t.x + len, t.y)]);
                        }
                    }
                    leaders
                }
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        // 尺寸标注（TCH_DIMENSION2）尺寸线 + 尺寸界线 + 箭头斜线 + 尺寸数值：逆
        // GetDimCurve@TDbDimension2 + GetDefaultText@TDbDimension2 + GetTips@TDbDimension2。
        // 真正格式 V9 的 graphic_data 为空（尺寸几何不在 proxy graphics），从 raw_data 的
        // main 流位置点 + text 流 tail 加密字段推导：尺寸线 = 位置点沿垂直方向偏移
        // (dist2dimline×scale) 后沿方向角延伸 Σ段值（两箭头端点连线）；尺寸界线 = 各测量点
        // （位置点 + Σ段×方向）垂直延伸到尺寸线。段值已含图元比例（mm），dimension_segments
        // 输出即 WCS mm，直接渲染。
        let mut dim2_arrow_tips: Vec<(f64, f64, f64, f64)> = Vec::new();
        let mut dim2_texts: Vec<cadcraft_doc::TianzhengText> = Vec::new();
        let dimension2 = if e.dxf_class == "TCH_DIMENSION2" {
            craft_dwg::tianzheng::TianzhengReader::from_raw(&e.raw_data, e.handle_bits)
                .as_mut()
                .and_then(|r| r.read_tdb_dimension2())
                .map(|f| {
                    // 箭头斜线 = 尺寸线两端点 + 沿尺寸线向外的方向（真正格式 graphic_data 空，
                    // 箭头不在 extract_arrow_tips，故这里从尺寸线几何推导，画法同报存格式 45° 斜线）。
                    dim2_arrow_tips = f.dimension_arrow_tips();
                    // 尺寸数值 = 各段值（mm），位于尺寸线上各段中点，再沿法向偏移到尺寸线上方。
                    // 字高 = 标注字高 3.5 图纸单位 × 图元比例；旋转 = 尺寸线方向角（归一化到
                    // [-π/2, π/2] 保证文字不颠倒）；对齐 = 11（居中/基线，数值居中于段中点）。
                    let height = 3.5 * f.scale;
                    let (nx, ny) = (-f.angle.sin(), f.angle.cos());
                    let (ox, oy) = (nx * height / 2.0, ny * height / 2.0);
                    let mut rot = f.angle;
                    while rot > std::f64::consts::FRAC_PI_2 {
                        rot -= std::f64::consts::PI;
                    }
                    while rot < -std::f64::consts::FRAC_PI_2 {
                        rot += std::f64::consts::PI;
                    }
                    dim2_texts = f
                        .dimension_texts()
                        .into_iter()
                        .map(|(x, y, v)| cadcraft_doc::TianzhengText {
                            x: x + ox,
                            y: y + oy,
                            text: v,
                            height,
                            width_factor: 1.0,
                            rotation: rot,
                            alignment: 11,
                            line_spacing: 0.0,
                            page_width: 0.0,
                            font: style_font.clone(),
                        })
                        .collect();
                    f.dimension_segments()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        // 尺寸箭头斜线（真正格式）追加到 arrow_tips；报存格式的已在 extract_arrow_tips 里。
        arrow_tips.extend(dim2_arrow_tips);
        // 尺寸数值追加到 texts（真正格式 TCH_DIMENSION2 无 type38 文字、read_tdb_text_full
        // 也不产文字，数值由 GetDefaultText 从段值生成，故这里单独补上）。
        texts.extend(dim2_texts);
        let handle = cadcraft_doc::Handle(e.handle);
        let class_name = e.dxf_class.clone();
        let raw_data = e.raw_data.clone();
        let handle_bits = e.handle_bits;
        d.model.modify(handle, |entity| {
            if let cadcraft_doc::EntityKind::Unknown(u) = &mut entity.kind {
                let tags = std::mem::take(&mut u.tags);
                let dxf_type = std::mem::take(&mut u.dxf_type);
                entity.kind = cadcraft_doc::EntityKind::Tianzheng(cadcraft_doc::Tianzheng {
                    class_name: class_name.clone(),
                    fields: fields.clone(),
                    raw_data: Some(raw_data.clone()),
                    handle_bits,
                    tags,
                    dxf_type,
                    segments: segments.clone(),
                    graphic_data: graphic_data.clone(),
                    texts: texts.clone(),
                    circles: circles.clone(),
                    polys: polys.clone(),
                    arrow_tips: arrow_tips.clone(),
                    elevation,
                    drawing_index,
                    composing_leaders: composing_leaders.clone(),
                    dimension2: dimension2.clone(),
                });
            }
        });
    }
}

/// Write a drawing in the format chosen by the name's extension. Images (PNG, SVG, PDF) show
/// model space fitted to its extents. DXF and DWG are written in the drawing's version
/// ([`save_version`]), DXF as ASCII.
pub fn write(d: &Drawing, name: impl AsRef<Path>) -> Result<Vec<u8>> {
    write_framed(d, name, None)
}

/// Like [`write`], with the DXF/DWG version and binary DXF chosen by `opts`. Binary applies to
/// DXF only; asking for it with another format is an error.
pub fn write_with(d: &Drawing, name: impl AsRef<Path>, opts: &SaveOptions) -> Result<Vec<u8>> {
    let name = name.as_ref();
    let version = opts.version.unwrap_or_else(|| save_version(d));
    match Format::from_path(name) {
        Some(Format::Dxf) => {
            let tags = dxf_write::tags(d, version);
            // Before 2007 the text is in the code page the header declares.
            let code_page = dxf_write::code_page(d, version);
            Ok(match (opts.binary, version.utf8()) {
                (true, true) => craft_dxf::write_binary(&tags, true).map_err(|e| IoError::Format(e.to_string()))?,
                (true, false) => craft_dxf::write_binary_in(&tags, &code_page).map_err(|e| IoError::Format(e.to_string()))?,
                (false, true) => craft_dxf::write_ascii_as(&tags, true).into_bytes(),
                (false, false) => craft_dxf::write_ascii_in(&tags, &code_page),
            })
        }
        // The DWG bridge reads our R2000 DXF and writes the DWG at the version asked for. Without
        // one, at least 2004: R2000 DWG has no true colours, transparency, table styles or
        // gradients, so a drawing from an R2000 DXF doesn't lose them by default.
        Some(Format::Dwg) if !opts.binary => write_dwg(d, opts.version.unwrap_or_else(|| version.max(Version::R2004))).map(|(dwg, _)| dwg),
        _ if opts.binary => Err(IoError::Format(format!("binary output is for DXF files, not `{}`", ext(name)))),
        _ => write_framed(d, name, None),
    }
}

/// [`write_with`], also returning what the file leaves out of the drawing: for a DWG, how many
/// records of each DXF type the DWG writer can't write (other programs' custom entities and
/// objects); for other formats, nothing.
pub fn write_noted(d: &Drawing, name: impl AsRef<Path>, opts: &SaveOptions) -> Result<(Vec<u8>, craft_dwg::Unwritten)> {
    let name = name.as_ref();
    if matches!(Format::from_path(name), Some(Format::Dwg)) && !opts.binary {
        return write_dwg(d, opts.version.unwrap_or_else(|| save_version(d).max(Version::R2004)));
    }
    write_with(d, name, opts).map(|b| (b, craft_dwg::Unwritten::new()))
}

/// The DWG bridge reads our R2000 DXF and writes the DWG at `version`, in the DWG worker when
/// there is one. The objects CADCraft keeps without modelling them are still in the groups of the
/// file they came from (`Foreign::version`, not `$ACADVER`, which SAVEAS changes), and the bridge
/// reads them as that version.
fn write_dwg(d: &Drawing, version: Version) -> Result<(Vec<u8>, craft_dwg::Unwritten)> {
    // 天正自定义实体靠 proxy class 保身份，只有 AC1027（2013）+ 的 DWG 能写自定义 class；
    // 更早版本 acadrust 只写它认识的 class，proxy 会被整体丢弃。含天正实体时至少存为 2013。
    let version = if has_tianzheng(d) { version.max(Version::R2013) } else { version };
    // grips 拖拽改了 segments/circles（运行时几何），保存前同步回 graphic_data/tags（一次性 clone）。
    let mut synced = d.clone();
    sync_tianzheng_segments(&mut synced);
    sync_tianzheng_circles(&mut synced);
    sync_tianzheng_polys(&mut synced);
    sync_tianzheng_texts(&mut synced);
    let (bridge, omitted) = dxf_write::dwg_bridge(&synced, version);
    let (bytes, mut unwritten) = craft_dwg::encode_kept_noted(bridge.as_bytes(), version.code(), synced.foreign.version.as_deref()).map_err(dwg_error)?;
    for (kind, omitted) in omitted {
        let count = unwritten.entry(kind).or_default();
        *count = count.saturating_add(omitted);
    }
    Ok((bytes, unwritten))
}

/// 图纸里是否有天正自定义实体（决定保存版本至少 2013，见 [`write_dwg`]）。
fn has_tianzheng(d: &Drawing) -> bool {
    std::iter::once(&d.model)
        .chain(d.layouts.iter().map(|l| &l.entities))
        .chain(d.blocks.values().map(|b| &b.entities))
        .any(|s| s.iter().any(|e| matches!(e.kind, cadcraft_doc::EntityKind::Tianzheng(_))))
}

/// Like [`write`], but image formats (PNG, SVG, PDF) show `window` (a model-space rectangle in
/// drawing units, centred and scaled to fit the image without distortion) instead of the
/// extents. Formats that are not images (DXF, DWG) ignore the window. The window is checked with
/// [`check_window`].
pub fn write_framed(d: &Drawing, name: impl AsRef<Path>, window: Option<Bounds2>) -> Result<Vec<u8>> {
    write_framed_noted(d, name, window).map(|(bytes, _)| bytes)
}

/// [`write_framed`], also returning what an image (PNG, SVG, PDF) draws short of the drawing
/// because of a render limit, one note each: the dashed runs drawn continuous
/// ([`undashed_note`]). DXF and DWG have none.
pub fn write_framed_noted(d: &Drawing, name: impl AsRef<Path>, window: Option<Bounds2>) -> Result<(Vec<u8>, Vec<String>)> {
    let name = name.as_ref();
    // A drawing template (.dwt) is DWG content.
    let format = Format::from_path(name);
    if format == Some(Format::Dwt) {
        let mut dwg = name.as_os_str().to_owned();
        dwg.push(".dwg");
        return write_framed_noted(d, PathBuf::from(dwg), None);
    }
    if let Some(w) = &window
        && is_image(name)
    {
        check_window(w)?;
    }
    let (bytes, undashed) = match format {
        Some(Format::Dxf | Format::Dwg) => (write_with(d, name, &SaveOptions::default())?, 0),
        Some(Format::Svg) => {
            let (svg, undashed) = svg::export_window_noted(d, &Space::Model, window);
            (svg.into_bytes(), undashed)
        }
        Some(Format::Png) => png_framed_noted(d, &Space::Model, 2400, 1600, window)?,
        Some(Format::Pdf) => pdf::pdf_noted(d, &Space::Model, &PdfOptions { compress: true, window, ..PdfOptions::default() })?,
        _ => return Err(IoError::Unsupported(ext(name))),
    };
    Ok((bytes, undashed_note(undashed).into_iter().collect()))
}

/// The note for `n` dashed runs an output drew continuous because of a dash limit
/// ([`cadcraft_render::DisplayList::undashed`]), or `None` when there are none.
pub fn undashed_note(n: usize) -> Option<String> {
    let runs = if n == 1 { "run" } else { "runs" };
    (n > 0).then(|| {
        format!(
            "{n} dashed {runs} (each a line, a curve or a polyline segment) drawn continuous: past the dash limit of {} pattern elements per run or {} per drawing",
            cadcraft_render::MAX_RUN_DASH_ELEMENTS,
            cadcraft_render::MAX_DASH_ELEMENTS
        )
    })
}

/// Whether `name` is written as an image (PNG, SVG, PDF), i.e. whether framing applies to it.
pub fn is_image(name: impl AsRef<Path>) -> bool {
    Format::from_path(name).is_some_and(Format::is_image)
}

/// Largest coordinate magnitude accepted in an export window.
pub const MAX_WINDOW_COORD: f64 = 1.0e12;

/// Validate an export window: finite corners within ±[`MAX_WINDOW_COORD`], and a width and height
/// that are positive and not vanishingly small next to the coordinates (at least 1e-9 of the
/// largest coordinate magnitude, and at least 1e-9 drawing units).
pub fn check_window(w: &Bounds2) -> Result<()> {
    let coords = [w.min.x, w.min.y, w.max.x, w.max.y];
    if coords.iter().any(|c| !c.is_finite()) {
        return Err(IoError::Format("export window: coordinates must be finite numbers".into()));
    }
    let mag = coords.iter().fold(0.0_f64, |m, c| m.max(c.abs()));
    if mag > MAX_WINDOW_COORD {
        return Err(IoError::Format(format!("export window: coordinates must lie within ±{MAX_WINDOW_COORD:e}")));
    }
    let min_side = mag.max(1.0) * 1e-9;
    let (width, height) = (w.max.x - w.min.x, w.max.y - w.min.y);
    if !(width >= min_side && height >= min_side) {
        return Err(IoError::Format(format!("export window: width and height must be positive (got {width} x {height})")));
    }
    Ok(())
}

/// Render a space to PNG, fitted to its extents.
pub fn png(d: &Drawing, space: &Space, width: u32, height: u32) -> Result<Vec<u8>> {
    png_framed(d, space, width, height, None)
}

/// Render a space to PNG showing `window` (centred, fitted without margin), or fitted to its
/// extents (5% margin) when `window` is `None`. Objects are drawn with their transparency, as on
/// screen.
pub fn png_framed(d: &Drawing, space: &Space, width: u32, height: u32, window: Option<Bounds2>) -> Result<Vec<u8>> {
    png_framed_noted(d, space, width, height, window).map(|(png, _)| png)
}

/// [`png_framed`], also returning the dashed runs it drew continuous because of a dash limit
/// ([`cadcraft_render::DisplayList::undashed`]).
pub fn png_framed_noted(d: &Drawing, space: &Space, width: u32, height: u32, window: Option<Bounds2>) -> Result<(Vec<u8>, usize)> {
    let list = cadcraft_render::build(d, space, &cadcraft_render::Options { transparency: true, ..cadcraft_render::Options::default() });
    let view = png_view(&list.bounds, width, height, window);
    let png = cadcraft_render::raster::render_png(&list, &view, &cadcraft_render::raster::RasterOptions::default())
        .ok_or_else(|| IoError::Format("render failed".into()))?;
    Ok((png, list.undashed))
}

/// The raster view a PNG export uses.
pub fn png_view(extents: &Bounds2, width: u32, height: u32, window: Option<Bounds2>) -> cadcraft_render::raster::View {
    match window {
        Some(w) => cadcraft_render::raster::View::fit(&w, width, height, 0.0),
        None => cadcraft_render::raster::View::fit(extents, width, height, 0.05),
    }
}

pub fn read_dxf(bytes: &[u8]) -> Result<Drawing> {
    dxf_read::read(bytes)
}
/// The drawing as R2000 ASCII DXF, whatever its own version ([`write_with`] chooses one).
pub fn write_dxf(d: &Drawing) -> String {
    dxf_write::write(d)
}

/// Regions, written as closed polylines.
mod dxf_region;

#[cfg(test)]
mod tests;
