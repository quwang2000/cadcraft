# 天正实体交互与渲染 剩余任务执行计划

> 2026-12-16 定稿。承接天正「读-改-写闭环」已打通后的剩余问题：
> 天正实体（尤其多行文本/表格/标高/做法引注）在 CADCraft 里**可选中、可编辑、渲染正确**。

## 背景与总根因

天正文字实体（`TCH_MTEXT`/`TCH_TEXT`/轴号/标高等）attach 后 `segments`/`circles`/`polys` 为空，只有 `texts` 有值。
而选中链路依赖 `prims()`/`bounds`，二者都不含 `texts`，导致纯文字天正实体**选不中**；
渲染侧则缺页宽换行、表格中线偏移、标高/引注几何等。

## 目标分组

### A. 天正文字可选中（纯开发，无逆向依赖）

**现状**：`prims()`（entity.rs:377）Tianzheng 分支只返回 segments/circles/polys，不含 texts；
`bounds_of`（extents.rs:920）fallback 用 prims → 纯文字实体 bounds 空；
`entity_distance_in`（select.rs:239）filled 列表不含 Tianzheng → 点选/窗口都选不中。

- **A1** `entity.rs` `prims()` Tianzheng 分支加 `texts → Prim::Point(x,y)`
- **A2** `extents.rs` `bounds_of` 给 Tianzheng 算 texts 文字框（字高×宽×旋转，复用 Text 的 text_box）
- **A3** `select.rs` `entity_distance_in` 把天正文字纳入框内命中（filled 或 in_text 类似）

**验证**：纯文字天正实体（多行文本/轴号）能点选 + 窗口选择，选中后 grips 显示。

### B. 天正文字可编辑（依赖 A，纯开发 + 落盘写回）

- **B1** `pick.rs` `edit_text_at` 加 `Tianzheng` 分支 → textedit 改 texts[].text
- **B2** `tianzheng.rs` `encode_texts`（:1796）写回文字内容（type38 payload offset 72 起 UTF-16LE + char_count）
- **B3** `palettes.rs`（:1472）天正文字加内容/位置/字高编辑行

**验证**：双击天正文字进 textedit，改内容保存落盘，再读正确。

### C. 多行文本页宽自动换行（纯开发）

**现状**：页宽 = `tail[5]`（+0x1a0，Frida 已坐实），但 `read_tdb_text`（:458）只读 tail[6] 行距，
跳过 tail[5]；`TDbTextFields`/`TianzhengText` 无 page_width 字段；`io/lib.rs:878` 只做 \r\n 硬换行。

- **C1** `read_tdb_text` 读 `tail[5]` → page_width（仅 TCH_MTEXT/cn:TDbMText）
- **C2** `TDbTextFields`（tianzheng.rs:1085）+ `doc::TianzhengText`（entity.rs:78）加 `page_width: f64`
- **C3** `io/lib.rs` attach 映射 + ×pscale
- **C4** 拆分/渲染按页宽字符累加换行（中文等宽，宽≈height×width_factor）

**验证**：多行文本超页宽自动换行，行距正确。

### D. 表格纵向垂直居中（纯开发）

**现状**：横向已修（x 取列中心，commit 26ec5bb）。纵向 `y` 取行上边界 + `draw.rs` valign 硬编码 Baseline，
文字基线贴行顶，非垂直居中（Frida 坐实 GetCellVerMode=2=kTextVertMid）。

- **D1** `read_tdb_text_full`/`extract_text_v9` TCH_SHEET 分支 `y` 改行中心 `y0-(row+0.5)*row_h`
- **D2** `draw.rs` 天正文字渲染对 `TCH_SHEET` 用 `valign=Middle`

**验证**：表格文字垂直居中到行中部。

### E. 标高几何（TCH_ELEVATION，需 Frida 动态读字段）

**现状**：字段 offset 已 Frida 坐实（顶点[+0x178]/基线[+0x1a8]/引线[+0x1a0]/标志[+0x170]，
bit2=HasBaseLine/bit3=HasLeader），但静态 tail 切分错位读不到精确值；
`draw.rs:311` 硬编码三角形（字高×2.5、方向按正负号），没画引线、没关联文本。

- **E1** Frida 脚本 hook `ExplodeOrDraw2d@TDbSymbElevation` dump 全部标高实体几何字段
- **E2** 用 dump 结果校准渲染：三角形方向（标志 bit）、引线（HasLeader 时画）、文本关联

**验证**：标高三角形方向对、有引线时画出、文本与符号关联。

### F. 做法引注（TCH_COMPOSING，需逆向 GetEcsOriginPt）

**现状**：文字是相对坐标，绝对位置=相对+插入基点；插入基点靠 `GetEcsOriginPt`（0x1c35ed40）
ECS 变换，静态未逆出；引注线几何未提取未渲染。

- **F1** 逆 `GetEcsOriginPt` 求插入基点（或从 tail/main 流读基点）
- **F2** 提取引注线（leader）几何
- **F3** 文本 + 引线关联渲染

**验证**：做法引注文字定位正确 + 引线画出。

### G. 表格真实列宽/行高（需 Frida dump GetColumn/GetRow）

**现状**：`read_tdb_sheet`（:616）column_widths 恒空、row_heights 混排；`read_tdb_text_full`
用固定网格 cols=6/col_w=2900/row_h=620。真实列宽/行高每列/行不同（Frida 坐实 offset：列宽
TSheetColumn+0x58、行高 TSheetRow+0x20），静态 tail 反序列化卡前导字段对齐。

- **G1** Frida 脚本主动遍历 GetColumn/GetRow dump 各表真实列宽/行高
- **G2** tail 反序列化（或 dump 值落表）静态读列宽/行高
- **G3** `read_tdb_text_full`/`extract_text_v9` 用真实列宽/行高（非固定网格）

**验证**：每列宽度不同，文字居中到真实列中部；表头行更高。

## 执行顺序与依赖

```
纯开发（可 agent 并行/逐个）：
  A（选中）──┐
  C（换行）──┼── 改动文件部分重叠，建议逐个推进
  D（纵向）──┘
  B（编辑）── 依赖 A，后做

需 Frida/逆向（需用户在终端前台跑脚本，agent 准备脚本 + 用户跑 + agent 落地）：
  E（标高几何，offset 已坐实，最易）
  G（表格列宽/行高，offset 已坐实）
  F（做法引注，GetEcsOriginPt 未逆出，最重）
```

## 关键文件与证据锚点

| 文件 | 关键行 |
|---|---|
| `crates/doc/src/entity.rs` | `prims()` :304、Tianzheng :377、`grips()` :722、TianzhengText :78 |
| `crates/doc/src/extents.rs` | `bounds_of` fallback :920 |
| `crates/engine/src/select.rs` | `entity_distance_in` :236、filled :239 |
| `crates/ui-egui/src/canvas/pick.rs` | `edit_text_at` :32 |
| `crates/render/src/draw.rs` | 天正渲染 :280、文字 :327、标高三角形 :311 |
| `crates/io/src/lib.rs` | attach 映射 :861、\r\n 拆分 :878 |
| `vendor/craft-libs-e1cf123/crates/dwg/src/tianzheng.rs` | `read_tdb_text` :398、`read_tdb_text_full` :491、`read_tdb_sheet` :616、`TDbTextFields` :1085、`encode_texts` :1796、`extract_text_v9` :2749 |

## 提交约定

- craft-dwg 改动 → vendor `craft-libs-e1cf123` 改 + 同步到 fork `craft-libs-fork`（commit+push quwang2000/craft-libs）。
- cadcraft 侧改动 → `E:\my soft\CADCraft` commit+push origin `tianzheng-dwg`。
- 每个目标完成后：`cargo build`（debug，更新 target/debug/cadcraft.exe）验证编译 + 用户验证效果。
