# 天正完整能力路线图

目标：让天正实体在 CADCraft 里成为「一等公民」——和普通 CAD 实体一样能打开、编辑、被 agent 修改，且全类型覆盖。

验收标准（用户 2026-12-09 定）：
1. 完美的打开：天正图纸渲染和天正/AutoCAD 里一致（文字/图形/表格）。
2. 天正实体能进入编辑状态（grips 拖拽 + 属性面板）。
3. 后台 agent 能像修改 CAD 实体一样修改天正实体（统一接口）。
4. 全类型天正实体覆盖（建筑/结构/机电）。

## 现状盘点

| 能力 | 墙 | 柱 | 门窗 | 文字 | 标注/符号 | 表格 |
|---|---|---|---|---|---|---|
| 渲染 | ✅ | ⚠️截面 | ⚠️ | ⚠️ | ⚠️ | ❌粗糙 |
| 编辑 | ✅ | ❌ | ❌ | ⚠️字段 | ❌ | ❌ |
| agent 改 | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ |

框架已存在（`draw.rs`/`grips.rs`/`palettes.rs`/`set_tianzheng_geometry` 都有 `Tianzheng` 分支），但只实现了墙。

## 里程碑

### M0 — 验证闭环（前置，穿插每个里程碑后）
改完的图纸能被天正/AutoCAD 正确打开。障碍 A：330/340 指针重映射 + ACAD_PROXY_OBJECT 丢失（见 docs/tianzheng-format.md）。
- 依赖用户配合：拿真图，改完在天正里打开确认。

### M1 — 完美的打开（渲染收尾）
三个缺口，都有逆向结论：
1. 表格坐标：用 `TDbSheet` 精确字段（+0x330 表位置 / +0x258 列 / +0x298 行 / +0x318 单元格）。序列化顺序已逆（见 tianzheng-format.md）。
2. 多行文本逐 part 字高：标题大字（STYLE XData 字高）vs 正文小字（实体字段 tail[1]）。
3. `cn:TDbMText` 内容提取 bug（现在显示类名，实际文字在 type38 图元）。

验收：打开真实图纸，文字/图形/表格和天正一致。

### M2 — 全类型能编辑（交互）
grips + 属性面板从墙扩展到：柱（位置/截面）、门窗（位置/宽高）、文字（位置/内容）、标注/符号（内容）。
- grips 基于 `Tianzheng.segments/circles/polys/texts`（几何提取已有）。
- 属性面板基于 `Tianzheng.fields`（字段已有）。

验收：CADCraft 里能选中/拖拽/改属性任意天正实体。

### M3 — agent 能改（统一接口）
`set_tianzheng_geometry` 从墙的 4 个 op（moveWall/moveSegment/setSegment/setThickness）统一成：
- 「实体类型 + 通用几何 op（move/set/scale）+ 字段 op」。
- 和修改 CAD 实体（`properties.set`）同样的接口形态。

验收：agent 脚本改天正实体和改 CAD 实体一样。

### M4 — 全类型覆盖
结构（梁 TDbStruBeam / 楼板 / 钢筋 / 节点）+ 机电（管段 TDbPipe / 风管 TDbHvacDuct / 桥架 TDbECabletry）。
字段读都逆完了（见 tianzheng-format.md），缺改。

验收：所有天正类型可读可改可写。

## 执行记录

- 2026-12-09：建此文档。开始 M1。
- 2026-12-22：接收 WorkBuddy 工作台记录（`docs/workbench/`，原始副本 `workbench-records/` 本机保存），并把实测踩坑沉淀到 [`docs/tianzheng-pitfalls.md`](tianzheng-pitfalls.md)；其中图框插入点偏移、渲染黑块/横线（R5/R6）列为待复验项。R7（MCP 不返回天正几何/文字）已修：`Tianzheng` 派生几何不再 `serde(skip)`，`texts`/`find_text` 加入天正文字分支并补了测试，仍待真实图纸复验。
