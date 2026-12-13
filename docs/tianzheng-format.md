# 天正 T20 自定义实体 DWG 序列化格式（逆向笔记）

> 逆向来源：`C:\Tangent\T20-PlugInV8.0\sys24x64\tch_kernal.arx`
> （天正 T20 V8.0 全平台内核，AutoCAD 2024 对应版本；stripped x86_64，导入 acdb24.dll 等 ObjectARX 库，sha256 `e30522f3…b8eb4be`）
>
> **状态**：格式主体已还原；加密算法经汇编级验证。但 **尚未用真实 .dwg 样本实测**，且各实体派生类的具体字段语义未完全展开。

## 0. 重要修正（2026-11-12，第二次逆向）

首次逆向（本文件其余章节）有几处**关键结论是错的**，已在第二次逆向（逆 `TDbWall`/`TWallData`/`TEntityField` 虚函数链 + 实测 `TIANZHENTEST_modified.dwg` 与 `02 配电装置室建筑施工图_t5.dwg`）中修正：

1. **`+0xd0` 子对象不是几何，是 `TDbXDataMap`（数据映射容器）**。vftable=`0x1c675a60`，`dwgOutFields`@`0x1c40e840` 写「字段名→内存偏移」映射表（11 个 filer 间接调用）。本文件第 4 节把 `+0xd0` 当「子对象几何」、第 9 节把「子对象 DwgOut 0x1c40e840」当几何，均错。

2. **墙几何是 `TWallData`，在 `+0x130` 偏移**（非 `+0xd0`）。继承链：`TDbWall(+0x00)` → `TDbCurveEntity(+0x00)` → `TEntityBase(+0x18)`。`TWallData` 继承 `TGGeCurveSegment`（几何曲线段），构造接收 `TADSGePoint3d×2 + double` = **起点/终点/高度**。另有 `TWallBase @+0x208`。`TWallData` vftable 槽[10] 是析构函数，几何序列化不在其虚函数。

3. **DataType case 映射**（`TEntityField::DwgOut`@`0x1c469880`，索引表 `0x1c469c44` + 跳转表 `0x1c469bf0`）：只有 `0(bool)/1-2(char)/3(byte)/4(uint16)/5(int16)/6(int32)/7(uint)/100(嵌套字段容器)/101(string)/200-210(double BD)` **写 main 流值**；**`8-99` 与 `102-199` 是 default return，不写 main 流值**。实测字段类型 `164/32/173/67/161/162/146/114/10` 全不写值——之前 `tz_decode` 把它们当 double/byte 读，是「double 垃圾值」「main 流 [451,777) 来源不明」的根源（错位 124 bit）。

4. **真实生产图纸的墙几何在 proxy graphics 的类型 6 图元**（acadrust `ProxyGraphicRecord::Unknown{record_type:6}`），payload 52 字节 = `u32 顶点数(=2) + 起点(X1,Y1,Z1) + 终点(X2,Y2,Z2)`，6 个 double LE。墙 = 多个类型 6 图元（每段路径一个；简单墙 2 段、复杂墙 18 段）。坐标是建筑坐标 mm（如 X=137026.85/Y=4505.88），双线墙间距=墙厚 240mm。已实现 `cadcraft_dwg::tianzheng::extract_wall_segments` 提取（commit `aa85032`）。**binary 格式（TIANZHENTEST）graphic_data 仅 8 字节，几何在 text 流加密固定字段**（`decrypt_field` 解密得 ASCII 数字）。

5. **几何回写已实现（`encode_wall_segments` 逆操作）**：`encode_wall_segments(graphic_data, segments)` 把新 segments 反向构造成类型 6 图元（payload 重写为 `u32 2 + 6×f64`，其余图元原样保留；**段数必须等于类型 6 图元数**，否则拒绝）。保存路径：`cadcraft_io::move_tianzheng_wall`/`move_tianzheng_segment`/`set_tianzheng_segment` 改 `Tianzheng.segments` → `encode_wall_segments` 生成新 graphic_data → `sync_tianzheng_graphics` 写回 tags 的 `160`(i64)/`92`(i32) 长度 + 紧跟的 `310` 段（graphics 段在 `162`/`96` text bits 之前，与 data 的 `161`/`93`+`310` 段区分）。命令层经 `properties.set` 的 `tianzhengGeometry` 参数（`{"op":"moveWall|moveSegment|setSegment|setThickness", ...}`）接入，hook 为 `tianzheng_geometry_setter`。端到端已验证（真实图纸 52 墙，平移 (1000,2000) → 保存 → 再读坐标一致）。**`set_thickness` 已实现（仅直墙）**：`set_tianzheng_thickness` 改 2 段平行双线的间距（墙中线不动，双线各沿法线移动 `(new-old)/2`），端到端验证 240→300mm 落盘成功；拐角/开洞墙（3+ 段）返回 false，AI 用 `setSegment`/`moveSegment` 自算坐标。

6. **binary 字段命名方法**：字段名（`T20xx`）是字符串常量，被 getter/setter 函数引用，函数名即语义（`feature_find` 搜字段名 → 找 `Get/Set…@类名`）。`TDbWall`(TCH_WALL) 字段映射：`T20b2`=HatchPattern 类型(byte)、`T20b3`=LineHatch 线填充标志、`T20s4`=HatchPattern 名("实心材料")、`T20u6`=HatchColor 填充颜色、`T20s14`=WallMat 墙材料("砖墙")、`T20s1`=Grade 等级("A级")、`T20u11`/`T20u16`=InsulateLine 保温层线。**纠正**：`T20d7`=OutCircleTextAlignment 属 `TDbSymbDrawingIndex`（图纸索引符号）、`T20d12`=SourceExtentY 属 `TDbSymbIndexPointer`（索引指针符号），**不是墙字段**（旧版误归 TDbWall）。故 binary 的 TCH_WALL 字段全是「填充/保温/材料」**属性**（T20b/s/u）。**墙高/墙厚在 `TWallData` 子对象（`TDbWall+0x130`）的固定 double**：墙高 = `TWallData+0x70`（`TDbWall+0x1A0`，`GetHeight` 汇编 `movsd [rcx+0x70]`），墙厚 = `TWallData+0x60 + 0x68`（`TDbWall+0x190+0x198`，`GetWidth` 汇编 `[rcx+0x68]+[rcx+0x60]` 取绝对值 = 左右半厚之和）；几何（起点/终点/bulge）也在 TWallData。序列化版本>11 走 `TgDataEncrypt` 加密，≤11 明文。

7. **天正文字在 proxy graphics 类型 38 图元**（实测 TCH_TEXT/TCH_DIMENSION/TCH_OPENING/TCH_ELEVATION）。payload 布局：`x(f64) y(f64)` 是插入点（建筑坐标 mm），偏移 16/24/32 是 0，偏移 40 是缩放因子（恒 1.0），**偏移 48/56 是旋转方向的**方向余弦** `(cos, sin)`**（单位向量：水平 `(1,0)`、垂直 `(0,1)`、坡度箭头 `(0.993,-0.118)`），旋转角 = `atan2(sin@56, cos@48)`；偏移 72 起是 UTF-16LE null 结尾的文字内容，其后 `char_count(u32，对齐到 4)`，再对齐到 8 后是 `height(f64)`（如 297.5）与 `width_factor(f64)`（如 0.70588），更后面是字体名 `SIMPLEX`/`GBCBIG`。**上标/下标文字**（`^U2^U` 控制码对应）的 height 字段布局不同（读到 0 = 继承主文字），已用「扫描 50..5000 范围 + 继承主文字高度」启发式处理。已实现 `extract_text_entities` 提取（含 rotation）+ 渲染层按 `Text` 画出（原「offset 48=旋转角」结论作废）。

8. **图元类型全景与几何图元格式**（真实图纸 `_t5.dwg` 实测，已全部解析）：
   - **type 2 圆**（75）：7×f64 = 圆心(x,y,z) + 半径 + 起点角 + 终点角 + 法线 z（1.0=完整圆）。建筑图半径 400mm = 圆形柱。→ `extract_circles`。
   - **type 6 线段**（3210）：`u32 顶点数(2) + 起点(X1,Y1,Z1) + 终点(X2,Y2,Z2)`，6×f64。墙双线/尺寸线。→ `extract_wall_segments`。
   - **type 6 零长度点**（663）：起点=终点 = **尺寸标注箭头尖端**（尺寸线端点外 300mm）。方向 = 从最近线段端点指向尖端（轴对齐单位向量）。→ `extract_arrow_tips` + 渲染实心三角形（固定 250mm）。
   - **type 9 填充多边形**（35，全是 TCH_COLUMN 柱截面 4 顶点矩形）：`u32 顶点数 + N×(x,y,z 各 f64)` + 尾部 36B 填充属性。→ `extract_polys`。
   - **type 38 文字**（2563）：见第 7 点。
   - **控制/属性图元**（type 14/16/18/20/22-26，4-8B 固定值）：颜色/线型/计数/状态，不需渲染。
   - **type 33 箭头/符号**（1019，33-64B 多子类型）：u32[0]=payload 长度、u32[1]=子类型标志。带坐标的箭头子类型（0x00800005）仅 63 个，全在 TCH_MULTILEADER（引线箭头 48）+ TCH_DRAWINGINDEX（15），payload 布局 `u32 长度 + u32 子类型 0x00800005 + u32 0 + u32 常量 0x09049404 + 0x02`，尖端 = offset 17/25 的 f64 LE（建筑坐标 mm）；其余（47B 0x41 等）是属性子类型（无坐标）。引线折线本身是同一实体的 type 6 线段（已由 `extract_wall_segments` 渲染）。**已并入 `extract_arrow_tips`**（方向 = 从最近 type 6 线段端点指向尖端），与尺寸箭头一起渲染实心三角形。

## 1. 概述

天正 T20（Tangent）在 DWG 中通过 ObjectARX 自定义实体（代理实体 proxy entity，DXF 类名 `TCH_*`）存储建筑 / 结构 / 给排水 / 暖通 / 电气对象。不经过天正运行时，第三方 CAD 只能看到 `ACAD_PROXY_ENTITY`，读不到真实几何与属性。

`tch_kernal.arx` 是天正全平台共享内核。所有自定义实体从基类 `TEntityBase` 派生，序列化入口是 `TEntityBase::DwgOutFields` / `TEntityBase::DwgInFields`。

## 2. 实体类清单（proxy DXF 类名）

字符串直接提取自二进制，按专业分组：

| 专业 | DXF 类名 |
|---|---|
| 建筑 | `TCH_WALL`、`TCH_COLUMN`、`TCH_OPENING`、`TCH_SPACE`、`TCH_CURTAIN_WALL`、`TCH_WALL_PATCH`、`TCH_BALCONY`、`TCH_CORNER_WINDOW`、`TCH_BAND_WINDOW`、`TCH_CAMERA`、`TCH_APRON`、`TCH_ASCENT`、`TCH_AXIS_LABEL`、`TCH_BLOCK_INSERT`、`TCH_MVINSERT`、`TCH_DIMENSION`、`TCH_DIMENSION2`、`TCH_RADIUSDIM`、`TCH_FLOORLINE`、`TCH_CURVEMESH`、`TCH_CURVEMESH2`、`TCH_STAIR` 系列 |
| 结构 | `TCH_STRUBEAM`、`TCH_STRU_FLOORSLAB`、`TCH_STRU_HOLE`、`TCH_STRUSELFBASE`、`TCH_STRUBARBASE`、`TCH_STRUSLABHOLE`、`TCH_STRUHANGER`、`TCH_STRUNODEPOINT`、`TCH_STRUPLAINNUMBER`、`TCH_STRUREINBAR`、`TCH_STRUSECTSTAIR`、`TCH_STRUSTIRRUP`、`TCH_STRUSYMBFOCUS`、`TCH_STRUSYMBINSITU`、`TCH_STRU_WCOLUSECT`、`TCH_STRUEXENTSZONETABLE` |
| 给排水 | `TCH_PIPE`、`TCH_PIPEVALVE`、`TCH_PIPEFITTING`、`TCH_PUMP`、`TCH_FLANGE`、`TCH_DOUBLELINEPIPE`、`TCH_VPIPEDIM`、`TCH_TRENCH` |
| 暖通 | `TCH_DBHVACDUCT`、`TCH_DBHEQUIPMENT`、`TCH_DBHFITTING`、`TCH_RADIATOR` |
| 电气 | `TCH_CABLETRY`、`TCH_EEQUIPMENT`、`TCH_EFITTING`、`TCH_EQUIPMENT` |
| 其他 | `TCH_SECTIONPATHSIGN`、`TCH_Section`、`TCH_TESTSECTIONPLANE`、`TCH_TESTSECTIONLINE`、`TCH_KATANA`、`TCH_FIREZONE`、`TCH_FLOORRECT`、`TCH_EVACPATH`、`TCH_PROTECT_ENTITY`、`TCH_AREAREDLINE`、`TCH_REIN_INDEX_DIM`、`TCH_TDBINSIGHT`、`TCH_DRAWINGNAME`、`TCH_SYMB_*` 系列、`TCH_GROUP` / `TCH_HIDE_GROUP`、`TCH_DBCONFIG` / `TCH_DBPSCONFIG` |

另有 `_TCH_` 前缀的内部/隐藏类名（`_TCH_SOLID`、`_TCH_SPACE`、`_TCH_WINDOW`、`_TCH_AXIS`、`_TCH_DIM`、`_TCH_LABEL` 等）。proxy 应用名（app name）为 `TCH_KERNAL`。

## 3. 数据混淆算法（`TgDataEncrypt`）

天正对写入 DWG 的**实体固定字段**做混淆（不是真密码学加密）。

- **启用条件**：仅 DWG 2004+（保存版本号 ≥ 16，即 R2004 起）启用；更早版本明文直写。
- **密钥**：`0x05`，硬编码（来自常量 `0x528` 的第二字节），与保存版本无关。

算法（对称）：

```
加密 = 每个字节 b → ('A' + b/26)('A' + b%26)，其中 b = 原字节 ^ 0x05
解密 = 每两个字母 ((c0-'A')*26 + (c1-'A')) → 字节 = b ^ 0x05
```

即：先 XOR `0x05`，再做 Base-26（两个大写字母表示一个 0–255 字节）。

对应函数（stripped 内部名）：
- `TDEncrypt` = `sub_1c49b4b0`
- `TDUnEncrypt` = `sub_1c49b320`
- 上下文构造 = `sub_1c49b310`（写死 `0x528`）

因为 Base-26 只编码低字节（0–255），天正**只加密可单字节表示的内容**——数值/布尔先 `swprintf` 成 ASCII 字符串，再加密。因此密文是原字符串两倍长度的大写字母串。

## 4. 实体序列化结构

`TEntityBase` 内存布局（偏移，x86_64）：

| 偏移 | 内容 |
|---|---|
| +0x08 | double |
| +0x10 | double |
| +0x20 | 对象列表（`TDPtrList`，软指针 id） |
| +0x60 | 对象列表（`TDPtrList`） |
| +0xa0 | `TEntityFields` 字段容器 |
| +0xd0 | 子对象（有独立虚表） |
| +0x110 | `TWCString`（产品标识 GUID） |

`TEntityBase::DwgOutFields` 写序：

1. 版本相关前置（据 DWG 保存版本分支）
2. 固定字段（两个 double、两个对象列表）→ **经 `TgDataEncrypt` 加密**
3. `TEntityFields` 字段容器 → **明文**
4. 子对象（+0xd0）
5. 产品标识 GUID 字符串（6 选 1，明文）

## 5. 字段容器格式（明文）

`TEntityFields::DwgOut`（字段数 + 逐字段）：

```
[字段数 int32]                       # 明文
  每个字段 TEntityField::DwgOut:
    [字段名 wchar]                   # 明文
    [数据类型 int16]                 # 明文，枚举 0..210
    [字段值]                         # 明文，按类型经 filer 直写
```

`TEntityField` 布局：+0x10 存数据类型（int16），+0x18 起存值数据。字段值通过 `GetData` 取出后由 `AcDbDwgFiler` 虚函数直写，不经加密。

## 6. 加密边界（关键结论）

- **实体固定字段**（`TEntityBase` 及各派生实体自己的成员：坐标、尺寸、对象 id 列表等）→ **加密**
- **命名字段容器**（`TEntityFields` 内的字段名 / 类型 / 值）→ **明文**

不要误以为天正实体数据全加密——命名字段容器是明文的，可直接解析。

## 7. 产品标识 GUID

`TEntityBase::DwgOutFields` 末尾按全局枚举写 6 个 GUID 之一（疑似区分建筑/结构/给排水/暖通/电气/其他产品系列）：

```
{B0713E6B-AFF6-4871-A273-7896834D6676}
{CE0D96A4-364C-46C2-B793-D33FD4CE9C92}
{209943AA-4212-4AFA-BB0C-AB88470D5E81}
{2143F26C-50DE-40D1-8DC1-33A8F24F5E74}
{FB4404A7-2317-4C60-90E7-DEE93987E6F6}
{20DE790C-46D3-4D54-89D6-B09837DBBD7E}
```

## 8. 参考实现

解密/加密的独立参考实现见 `reference/tianzheng_crypt.py`。

## 9. 样本实测（TIANZHENTEST.dwg，已坐实）

用 `crates/dwg/src/tianzheng.rs`（`read_tianzheng` + `extract_text_stream` + `parse_text_strings`）实测解出 TCH_WALL 的 text 流 45 个字符串，结构：

```
[0]  {61309675-BD2E-44BE-B870-B80B03BB3A76}   产品 GUID（明文）
[1-6] 乱码 ×6                                 加密的固定字段
[7]  TDBXDATAMAP_BLOCK_BEGIN_                  字段容器开始标记（明文）
[8-23] T20b2 / T20b3 / T20d12 / T20d7 / T20s9 / T20u6 ...  字段名（明文，与加密字段值交替）
[24] TDBXDATAMAP_BLOCK_END_                   字段容器结束标记（明文）
[25] {209943AA-4212-4AFA-BB0C-AB88470D5E81}   关联对象 GUID（6 个产品 GUID 之一）
[26+] 乱码                                    更多加密字段
```

**坐实的结论**：
- 字段容器是明文的，边界是 `TDBXDATAMAP_BLOCK_BEGIN_` / `TDBXDATAMAP_BLOCK_END_`。
- 字段名格式 `T20` + 类型字母 + 序号（如 `T20b2`、`T20d7`、`T20s9`、`T20u6`）。
- 加密字段（固定字段 + 字段值）以乱码出现在 text 流，需进一步解密（见下）。

### 字段名类型字母（DataType 分类，逆向确认）

字段名 `T20` + 类型字母 + 序号，类型字母决定字段值类型和存储位置：

| 前缀 | 类型字母 | 类型 | 值存储 | 样本字段值示例 |
|---|---|---|---|---|
| `T20b*` | b | byte/bool | main 流（bit 编码） | 数值 |
| `T20d*` | d | double | main 流（bit 编码） | 数值（坐标/尺寸） |
| `T20s*` | s | string | text 流（明文） | `A级`、`填充墙`、`多孔材料`、`保温层` |
| `T20u*` | u | uint | main 流（bit 编码） | 数值 |

统计（tch_kernal.arx 内）：`T20b`×3、`T20d`×9、`T20s`×7、`T20u`×2。

### main 流结构（DataType 位编码，实测解出）

main 流（`raw_dwg_data[0..text_start]`）= `[字段数 int32(BL)][逐字段：类型 RC 1字节 + 值]`。

实测 TCH_WALL：字段数 = 27，字段类型用 **RC（raw char，1 字节）** 编码，读出的 DataType 值：

```
字段 0-1: 类型 2   = byte/bool（对应 T20b2/T20b3）
字段 2-3: 类型 202/164 = double 子类型（**非** T20d12/T20d7——那两字段属符号实体，见第 6 点；此处 double 疑为墙几何/尺寸，未精确命名）
字段 4-5: 类型 32  = string（对应 T20s1/T20s14，值在 text 流）
字段 6-11: 类型 0  = 空/未设置
字段 12:  类型 2   = byte
字段 13:  类型 173 = ?
字段 16-20: 类型 67/161/162/146/7 = uint 等子类型
字段 21:  类型 32  = string
字段 22-23: 类型 114/10 = ?
字段 24-26: 类型 0  = 空
```

**已确认的 DataType 分类**（索引表 `0x469c44`：DataType 0-210 → 20 个基础类型 case + 1 个 default）：

- DataType 0-7 → 索引 0-6（bool/char/byte/uint16/int16/int32/复杂）
- DataType 8-99 → default（return，不写 main 流）
- DataType 100-101 → 索引 7/8
- DataType 102-199 → default
- DataType 200-210 → 索引 9-19（double 等）

### 字段值 bit 编码（实测解出）

字段值按 DataType 编码（`TEntityField::DwgOut` 的 switch case 逆向）：

| DataType | 索引 | case 槽位 | 类型 | bit 编码 |
|---|---|---|---|---|
| 0 | 0 | 0x170 | bool | BB（1 bit）|
| 1/2 | 1 | 0xb0 | char | RC（1 字节）|
| 3 | 2 | 0x160 | byte | RC（1 字节）|
| 4 | 3 | 0x120 | uint16 | BS |
| 5 | 4 | 0x150 | int16 | BS |
| 6 | 5 | 0x110 | int32 | BL |
| 7 | 6 | 0x140 | 复杂 | 待逆向 |
| 100 | 7 | 多函数 | 复杂 | 待逆向 |
| 101 | 8 | 0xd0 | string | text 流 |
| 200-210 | 9-19 | 0x190-0xf0 | double 等 | BD |

**关键发现**：switch 的 default case 是 `return`（`0x469bda`），即 DataType 8-99、102-199（190 个 DataType）的字段值**不通过 TEntityField::DwgOut 直接写 main 流**。

**关键结论（几何数据位置）**：main 流的字段值只占约 225 bit（基础类型 bool/char/double），剩余的 326 bit（main 流 [451, 777)）是 **TEntityBase 子对象（+0xd0 偏移）的序列化**——子对象是几何数据容器（墙的路径/高度/方向），其 DwgOut（虚函数）写 main 流。即：

```
main 流 = 字段数(BL) + 字段类型×N(RC) + 字段值(基础类型)
        + 子对象几何数据(+0xd0 的 DwgOut 输出)
```

天正实体的**几何核心在子对象（+0xd0）**，字段容器只存属性（材料/等级/尺寸），子对象存几何（路径/坐标）。

### 子对象（+0xd0）几何结构（逆向确认）

子对象是几何数据容器：构造函数 `0x1c409d20`、vftable `0x1c675a60`（5 虚函数）、DwgOut `0x1c40e840`、DwgIn `0x1c40e480`。

DwgOut 写 9 个字段（几何数据）：

| # | 槽位 | 类型 | 语义 |
|---|---|---|---|
| 1 | 0xd0 | string | 类型标识 |
| 2 | 0xd0 | string | ? |
| 3 | 0x110 | int32 | 路径点数（float 截断） |
| 4 | 0xa0 | 指针 | 对象引用 |
| 5 | 0x190 | double | 高度/厚度 |
| 6 | 0x110 | int32 | 整数 |
| 7 | 0x90 | 指针 | 对象引用 |
| 8 | 0xd0 | string | ? |
| 9 | 0x1d0 | double | double |

`0x90`/`0xa0` 槽位是**指针/对象引用**（非 Point2d/Vector3d），几何坐标是 double 字段（0x190/0x1d0）+ 整数（路径点数）。

## 9.5 V9 真正天正格式解密（2026-11-16 实测，取代第 3 节的加密算法）

> 第 3 节的「XOR 0x05 + Base-26('A'..'Z')」只适用于 **V8 测试文件**（TIANZHENTEST）。
> **真正天正图纸**（`02建筑图纸/02 配电装置室建筑施工图.dwg`，AC1032/DWG2018，967 个实体
> 22 种类型）用的是另一套参数，实测如下。

### 加密算法（实测定论）

加密固定字段 = **Base-26 编码，偏移 `0xD0`，无 XOR**：

```
密文 = chr(0xD0 + b//26) + chr(0xD0 + b%26)   # 每明文字节 b → 两个 U+00D0..U+00E9 字符
明文 = (c0-0xD0)*26 + (c1-0xD0)                # 解码即是明文 ASCII 数字
```

密文字符范围 `U+00D0..U+00E9`（`Ð`..`é`），不是 V8 的 `0x18B..0x1A4`（也不是文档第 3 节
误写的 `'A'..'Z'`）。**无 XOR**。明文是数值的 ASCII：整数用 `%d`（`"405"`/`"700"`），
double 用定点 `%f`（`"0000000000000000.00817"`）。

### text 流布局（逐串 `read_variable_text`，BS 长度 + UTF-16LE）

```
[产品 GUID（明文 UTF-16）]
[加密固定字段 × N]          ← 解密见上
[字段容器块]                 ← 明文，见下
[关联对象 GUID（明文）]
[加密固定字段 × M]
```

### 字段容器（明文，两类位置）

1. **中文语义字段名 + 值**（在 `TDBXDATAMAP_BLOCK` 块**之前**）：如 TCH_OPENING 的
   「门口线偏移距离」「门窗用途」=「乙级防火门」、门编号「FM乙1122」；TCH_COMPOSING 的
   「圆点大小」。值是中文字符串。
2. **`T20xx` 字段名**（在 `TDBXDATAMAP_BLOCK` 块**之间**）：如 TCH_DIMENSION2 的
   `T20V9_dRealDist2DimLine`（V9 字段名前缀 `T20V9_`，非 V8 的 `T20`）。值在 main 流。

TCH_WALL 的字段容器为空（墙属性在加密固定字段）。

### 实现

`crates/dwg/src/tianzheng.rs`：`decrypt_field_v9` / `decrypt_field_auto` / `decrypt_v9_str` /
`parse_tianzheng_fields_v9`（→ `TianzhengFields`）。参考 `reference/v9_decrypt.py`（已改为
正确算法）。

### 已解：double 大数 = 坐标 mm × 2^36（精确）

坐标类加密字段解出 ~1e16 大数（`"9625357999999999.97030"`），**缩放 = 精确的 2^36**
（68719476736）：`坐标 mm × 2^36 = 大数`（Python 验证无误差）。之前「缩放非线性」是
报存/真正格式墙不对应（52 vs 62 墙）导致的假象。

完整编码：坐标 mm（如 `140067.393659`）→ ×2^36（setter/构造时）→ 大数
`9625357999999999.97030` → sprintf + 拆「整数/小数」两个 int（`TWallData::DoubleToTowInt`
机制，`sprintf("%.3f")` 后 `_wtoi` 拆整数/小数）→ Base-26（key2=0xD0 无 XOR）。

解码：`坐标 mm = 大数 ÷ 2^36`（`cadcraft_dwg::tianzheng::decode_coord_mm`，大数 >1e14 才
判为坐标）。实测 WALL 1A32D：点1=(140067.39, 115912.55)、点2=(140067.39, 79150.22)，垂直墙
墙长 36.8m 合理。text 流大数 = 公共常量 `9100000100000080`（每墙相同，非坐标）+ 点1 X/Y +
点2 X/Y。**注意：墙起终点坐标在 text 流（Base-26 大数），不在 main 流**（main 流仅 459 bit）。

## 9.6 文字坐标 + Layout2Wcs 语义（2026-12-05 逆向坐实）

### Layout2Wcs = 布局类型 GUID 编码（非坐标变换）

`TEntityBase::Layout2Wcs` 有两个重载，**都不是坐标变换**：

- **输出重载**（`0x1c49ff30`，DwgOutFields 调）：查表返回「布局类型 GUID」字符串。表 = 100 个
  明文 GUID（`0x1c7183e0` 起，ASCII `{...}`）+ 103 个加密 GUID（`0x1c719400` 起，Base-26
  key2=0x3d 编码）。按类型索引返回（第 4 参 = this+0x108 + 2，版本>19 时；≤19 时第 4 参 =
  this+0x108 不加 2）。
- **逆变换**（`0x1c4a10e0`，DwgInFields 调）：从 GUID 字符串的 `[6]/[0x20]/[0x1c]`（新，版本
  ≥19）或 `[4]/[0x10]/[0x1e]`（旧）三个**单字符** `wtoi`，组合 `百*100 + 十*10 + 个` 存
  this+0x108（布局类型索引）。
- **解密**（`sub_1c4a2250`，版本≥19 路径）：Base-26 解码 `(c0-0x3d)*26 + (c1-0x3d)` + XOR
  （key1=`0xd3>>8`=0，无效果）。实测解出 `0x1c719400` 的加密 GUID =
  `{AE76A078-58CE-40C1-9D2A-13F04F003C34}`。

**修正**：第 9.5 节 text 流布局写的「产品 GUID（明文）」其实是 Layout2Wcs 输出的**布局类型
GUID**（非产品标识）。产品标识 GUID 是 DwgOutFields 末尾写的 `{FB4404A7-...}`。

### 文字坐标（真正格式 TCH_TEXT，dump_tz_precise 实测）

```
[0] 明文 GUID "{89F08ED8-...}"    ← Layout2Wcs 输出（布局类型 GUID）
[1] 密 "78816"                   ← fixed[0] = X 坐标（模型空间 mm 整数）
[2] 密 "0000000000000000.00914"  ← +0x08
[3] 密 "0000000000000000.706"    ← +0x10（layout rotation，度）
[4] 密 "500"                     ← 软指针 handle
[5..] TDBXDATAMAP_BLOCK + T20d1/d2/d4
[10] 明文 GUID "{209943AA-...}"   ← 关联对象 GUID
[11] 密 "405"                    ← tail[0] 样式ID
[12] 明文 "146.27m^U2^U"         ← 文字内容
[13] 密 "...5.132"               ← tail[1] height
[14] 密 "...0.005"               ← tail[2] rotation
[15] 密 "457"                    ← tail[3] alignment
[16] 密 "700"                    ← tail[4] byte
```

**X 坐标 = fixed[0]**（`extract_text_v9` 已正确取 `fixed_fields[0]`）。**Y 坐标分两类**
（见第 12.4 节坐实）：标注文字位置点 Y 序列化为 `tail[1]` 大数 ÷2^39（非零）；说明文字位置点
恒 (0,0,0)（序列化不写，`TDReadItem@TgDataEncrypt`(Point3d) 读 text 流加密字段）。说明文字 Y
在天正布局体系，静态不可得，需动态调试读运行时 `+0x160`。

## 9.7 表格实体 TDbSheet 序列化（2026-12-05 逆向）

TDbSheet（TCH_SHEET 门窗表/砂浆表）继承 TDbCurveEntity，序列化（`dwgInFields@0x1c2b5740`）：

```
基类 TDbCurveEntity → TGridStyle → TDividerStyle×3 → TSheetTitle
→ TSheetColumn×N（列：样式+分隔线+byte+列宽 TDReadDouble+样式+分隔线）
→ TSheetRow×M（行高）→ TGridRange×K（合并范围）→ TGridCell×L（单元格）
→ 3D 点（AcGePoint3d，表位置）
```

- **单元格文字**在 TGridCell（`TDReadItem(PEAG)`），对应 named_fields。
- **单元格坐标不存储**：TGridCell 无坐标字段，坐标由 `GetCellPoint(HH)` 从「位置 + 累计列宽/行高」计算。
- **列宽/行高/位置**是 TDReadDouble / 3D 点（加密 double，报存格式 ×2^39）。
- tail 坐标大数（÷2^39）分布：7 个不同值 = 列宽（6 列 + 边界），重复值 = 行高/行 Y。字段分组变长（合并单元格）。
- 精确行列渲染需逆 TGridStyle/TDividerStyle/TSheetTitle 的字段分组；当前 `extract_text_v9` 竖排近似。

## 10. 待完成

- [ ] 数值字段值（b/d/u）从 main 流位解码（需按字段顺序读取，字段名在 text 流、数值在 main 流交错对应）。
- [x] 墙（TDbWall）的固定字段语义：墙高 `TWallData+0x70`（TDbWall+0x1A0）、墙厚 `TWallData+0x60+0x68`（TDbWall+0x190+0x198），见第 6 点。柱/梁/管段等其他派生类仍待逆。
- [ ] 字段数据类型枚举（0..210）的完整映射（已确认 s/b/d/u 四类，其余类型待展开）。
- [x] `set_thickness`（改墙厚，直墙 2 段）：`set_tianzheng_thickness` 已实现（中线不动、双线沿法线各移 (new-old)/2）；拐角/开洞墙用 `setSegment`/`moveSegment` 原语让 AI 自算坐标。

## 11. 组合体（符号实体 = 文字 + 标注线）

天正的「做法标注」「引出标注」等是**组合体**（文本 + 自定义标注线），不是单实体。

**继承链**：`TDbSymbComposing → TDbSymbWithText → TDbCurveEntity → TEntityBase`。
`TDbSymbWithText` 有 **10 个子类**（箭头 TDbSymbArrow / 组合 TDbSymbComposing / 坐标
TDbSymbCoord / 图纸索引 TDbSymbDrawingIndex / 标高 TDbSymbElevation / 索引指针
TDbSymbIndexPointer / 修改 TDbSymbModi / 多引线 TDbSymbMultiLeader / 剖面 TDbSymbSection /
视线 TDbInSight），全是「带文字符号」。

**TDbSymbWithText 字段（5 个，10 类共享）**：

| 偏移 | 类型 | 语义 |
|---|---|---|
| +0x150 | 硬指针 AcDbHardPointerId | 文字样式 ID |
| +0x158 | double | height（字高） |
| +0x160 | double | rotation（旋转） |
| +0x168 | 硬指针 AcDbHardPointerId | 关联对象 |
| +0x170 | ushort | alignment（对齐） |

**TDbSymbComposing 字段（标注线几何）**：`+0x178` byte 标志、`+0x1b8` double 大数
（÷2^36=坐标）、`+0x180` AcGePoint2d 2D 点、`+0x198` AcGePoint2d 2D 点、`+0x1b0` 字符串
内容、`+0x1c0..+0x1e8` 5 个 double、`+0x1f0` byte、`+0x1e0` byte。

**指针类型区分（关键）**：
- **硬指针** AcDbHardPointerId（`TDWriteItem 0x1c4ae8f0`）：文字样式、关联对象（强引用）。
- **软指针** AcDbSoftPointerId（filer `writeSoftPointerId` 明文）：关联实体（弱引用）。fixed[3] 即软指针。

**4 通用模式**（覆盖全部天正实体，无需逐个类逆）：
1. 序列化框架（fixed + 字段容器 + Base-26 加密）
2. 几何编码（大数 ÷2^36 / double / 2D点 / 3D点）
3. 指针类型（硬指针 / 软指针）
4. 组合体模式（文字字段 + 标注线几何 + 指针关联）

**看图王（浩辰 DWGFastView）**：`IAecDbObject.grx` 识别天正实体靠 `IsCustomEntity`
（遍历 GcRxClass 继承链，类名=="TDbEntity"/"TDbCurveEntity"），解析靠 dwgOut/dwgIn
round-trip（复用天正 arx，非独立解析）。分专业：IAecDbObject(建筑)/IElecDbObject(电气)/
IHvacDbObject(暖通)/IMepDbObject(机电)/IWtDbObject(给排水)。

## 12. main/text 流结构 + 序列化函数地址（2026-12-06 逆向定论）

本节纠正旧地址错误并坐实序列化链（sys25x64/tch_kernal.arx，sha256
`21a350595f8d38d2250e93621cdae8a8e366e0ed2011cd6f1b394be949045261`）。

### 12.1 函数地址纠正（重要，旧地址多处记错）

| 函数 | 正确地址 | 旧误记 |
|---|---|---|
| `TEntityFields::DwgIn` | **0x1c4911d0** | 0x1c493060（实为 `SFD`） |
| `TEntityFields::DwgOut` | 0x1c491260 | — |
| `TEntityFields::SFD` | 0x1c493030 | — |
| `TEntityField::DwgIn` | **0x1c4fa010** | 0x1c4fb020（实为 `SetData`） |
| `TEntityField::SetData` | 0x1c4faff0 | — |
| `TEntityBase::DwgInFields` | **0x1c49a430** | 0x1c49c420（实为 `GetGrip`） |
| `TEntityBase::GetGrip` | 0x1c49c420 | — |
| `TDbText::dwgInFields` | **0x1c3a5f10** | 0x1c3a7520（sys24 地址混用） |
| `TDbText` 字段读取 | sub_1c3a5f68（0x1c3a5f10 尾调） | — |

### 12.2 raw_data 开头是 type_code（不是字段数）

acadrust 的 `raw_dwg_data`（merged record payload）开头是 **type_code**（`read_object_type`，
R2010+ AC1024+ 编码 = 2bit 前缀 + 条件字节：`00`→1字节、`01`→1字节+0x1F0、`10/11`→2字节 raw
short）。26B90 实测 `type_code=526`（读 10 bit）。**随后才是 main 流**（版本 byte `readByte`
vtable 0x158）。之前把 raw_data 开头当「字段数 BL」是错位根源，`extract_position_v9`/
`dump_main_stream` 均因此失效。

### 12.3 字段容器序列化链（坐实）

- `TEntityFields::DwgIn`（0x1c4911d0）：`readInt(vtable 0x108, 字段数)` + 循环
  `TEntityField::DwgIn`（每字段先构造 `TEntityField(默认字段名, type=0xffffffff)` 再读入）。
- `TEntityField::DwgIn`（0x1c4fa010）：`readString(vtable 0xc0, 字段名)` +
  `readShort(vtable 0x118, 16bit 类型)` + `switch(类型)`。跳转表 = byte 索引 `0x1c4fa410` +
  dword 表 `0x1c4fa3bc`；`type ≤ 0xd2(210)` 才有 case，否则 default 不读值。
- 字段容器在 `TEntityBase::DwgInFields`（0x1c49a430）里，版本门控顺序：
  `readByte(0x158 版本)` →（版本>9）Layout2Wcs 字符串 →（版本>12）rand ushort →
  `TDReadDouble(+0x08/+0x10)` → byte 标志 + 软指针列表 →（版本>4）`TEntityFields::DwgIn`
  （字段容器，this+0xa0）→（版本>5）TDbXDataMap（this+0xd0）→（版本>7）readString(GUID) →
  （版本>9）byte 标志。

### 12.4 位置点真相（TDbText::dwgInFields，Frida 实测坐实）

`TDbText::dwgInFields`（sys24 RVA 0x3a7520 / sys25 0x1c3a5f10）→ 基类 `TDbCurveEntity::dwgInFields`
→ `TEntityBase::DwgInFields` → 版本 byte 检查（≤4 继续）→ 版本 ≤2 明文 / >2 加密
（`TDReadItem@TgDataEncrypt`）。sys24 反汇编确认字段顺序与目标偏移：

```
readByte(版本) → TDReadHardPointerId(样式ID, rdi+0x180, @0x137d5d0) → 内容(明文, rdi+0x150) →
TDReadItem(Point3d, 位置点 rdi+0x158, @0x137dec0) → TDReadDouble(height, rdi+0x170, @0x137d4a0) →
TDReadDouble(rotation, rdi+0x178) → TDReadItem(alignment) → TDReadItem(byte, rdi+0x18c) →
软指针×2(版本>3)
```

- **位置点目标 = this+0x158(X)/+0x160(Y)/+0x168(Z)**（反汇编 `lea r9,[rdi+0x158]`），与
  `GetLocation`(0x7d540) / `SetLocation`(0x86cb0) 读写同一偏移。
- **Frida 实测（hook dwgInFields onLeave 读 this+0x158）：位置点非零！** 慈利团溪 _t5.dwg
  反序列化 407 个 TDbText，**325 个位置点非零**，值是 **WCS 模型坐标 mm**：
  `(40645.72, -7379.81, 0)`（40.6m,-7.4m）、`(112159.86, -446.05)`、`(-250564.91, 13008.63)`。
  **旧「位置点恒 (0,0,0)」结论作废**——那 82 个零值（407−325）才是说明文字（多行正文，位置点
  确实恒 0），325 个非零是标注文字。
- **位置点在 main 流**（不在 text 流）：`tail[1]` 大数 ÷2^39 是**别的字段**（不是位置点，
  位置点值 40645.72 与 tail[1] 大数 329.2 量级不同）。601c09bc「位置点=WCS=main流，1 字节标记
  + raw double」方向对。
- **TDReadPoint3d 反汇编（sys24 RVA 0x4adec0）坐实**：`cmp ecx,0x11` 分版本——<17 直接
  `jmp [filer+0x1a8]`（readPoint3d 读 main 流）；≥17 先清零栈点再 `call [filer+0x1a8]`，
  读 3 个 double 后 `unpcklpd` 重排 (x,y,z)→(z,x,y) 写目标。**位置点恒走 main 流**。
- **TDReadDouble 反汇编（sys24 RVA 0x4ad4a0）对比**：`cmp ecx,0x10` 分版本——<16 直接
  `call [filer+0x188]`（readDouble 读 main 流 BD）；≥16 走 `call [filer+0xc0]`（readString 读
  text 流加密）。所以 **height/rotation（版本≥16）在 text 流，位置点始终在 main 流**。
- **版本 3 的 main 流结构**（TEntityBase::DwgInFields `al≤8` 分支）：type_code → 版本 byte →
  `+0x08` double → `+0x10` double（这俩版本≤8 用 filer `readDouble` vtable 0x188 = **BD 位编码，
  占 main 流**，版本>13 才改走 text 流加密）→ TDbText 版本 byte → TDbText 字段版本 byte →
  位置点（readPoint3d）。`extract_position_v9` 已按此重写但仍未读对——bit offset 待精确定位。
- **位置点加密了（纠正「不加密」误判）+ 版本 20 重排**：hook `TDReadPoint3d` 读参数确认
  **版本=20**（≥17 重排 (Y,Z,X)→(X,Y,Z)）。但位置点的**明文 double 字节**（110890.36 =
  `295c8fc2a512fb40`、17554.10 = `666666668624d140` 等）在 raw_data 里**搜不到**（byte 对齐
  + bit 暴力 + ×2^36/×2^39 四种搜法均无命中）——说明 raw_data（acadrust raw_dwg_data）里的
  位置点是**加密的**。
- **readPoint3d 读的是「解密后 buffer」**：readPoint3d = acdb24.dll `AcDbMemoryDwgFiler::readPoint3d`
  （偏移 0x712b0），它读 `[rcx+0x38]` 的 buffer（`[rcx+0x40]`=当前字节位置、`[rcx+0x10]`=bit_shift），
  编码 = 1 字节标记 + raw double（apply_shift）。但**这个 buffer 是 DWG reader 解密后的 main 流**，
  不是 raw_data 原文——「readPoint3d 是标准函数」≠「位置点不加密」。加密发生在 main 流写入
  阶段（对应 `writePoint3d` vtable 0x1b0），是 main 流自己的加密（非 text 流 Base-26）。
- **待完成**：hook readPoint3d 读「解密后 buffer」明文字节（`[rcx+0x38]`+`[rcx+0x40]` 处），
  对比「解密前 raw_data」对应字节，反推 main 流加密算法（脚本 frida_buf2.py 已写好，差用户
  重新打开图纸触发一次）。

### 12.5 viewport 变换死路 + 软指针关联对象

- 慈利团溪 _t5.dwg 仅 2 个 VIEWPORT（3D50 空默认；3D54 `view_center=(57725,8210)`
  `view_height=65358`），3D54 scale≈10893，对文字布局坐标（0~85m）做 paper→model 变换得几百
  公里，明显错——**天正文字不走标准 DWG viewport 变换**，走天正自己的布局体系。
- 软指针（`fixed[3]`）指向关联普通实体（Line/Arc/Hatch），是模型坐标（几百米量级），与文字
  `fixed[0]`（布局坐标 0~85m）差约 150 倍。软指针只给「关联对象位置」，不是文字位置。

### 12.6 下一步（动态调试）

文字精确 WCS 坐标静态逆向已到头。唯一可靠手段 = Frida 读 `TDbText` 渲染时 `GetCenter`
（RVA 0x7d540）返回（this+0x140）。`TDbText` 默认不触发渲染（REGEN/缩放只渲染
TDbSheet/符号类），需用户在天正里**点选文字**触发 viewportDraw 才能读到。

## 13. 文字定位机制（对齐码 + Layout2Wcs 坐标变换，合并 REA 报告）

> 本节合并自另一份 REA 逆向报告（对象 sys25x64/tch_kernal.arx，imageBase 0x1c000000，
> 按字节手解 x86-64）。**补上了文字「错位」的两个根本原因**：对齐码平移 + Layout2Wcs 坐标
> 换算。字段偏移与本节前文（sys24 Frida 实测）**有 8 字节系统性差异**，需核实，先并记两版。

### 13.1 字段表（两版并记）

| 字段 | REA 报告(sys25) | Frida 实测(sys24) | 语义 |
|---|---|---|---|
| 文字内容 | +0x148 | +0x150 | `TWCString` |
| 锚点 X/Y/Z | +0x150/+0x158/+0x160 | +0x158/+0x160/+0x168 | `TADSGePoint3d` |
| 字高 | +0x168 | +0x170 | double |
| 旋转角 | +0x170 | +0x178 | double（度） |
| 宽度因子 | +0x178 | — | 从 AcDbText 移植 |
| 对齐码 | +0x180 | +0x188 | int32，0..14 |
| 页宽(仅多行) | +0x198 | — | double |
| 行距(仅多行) | +0x1a0 | — | double |

> 两版差 8 字节，方向一致（报告的偏移 = sys24 偏移 − 8）。可能 sys24/sys25 基类多一个成员，
> 或其中一方手解有误。**渲染/回写代码以 sys24（用户实际环境）为准**。

### 13.2 锚点不是文字起点 —— 对齐码机制（文字错位的根本原因）

- 锚点（+0x150 三个 double）存的**不是文字起点，而是「对齐码所指的那个点」**——对齐码变了，
  这个点的语义就变。默认对齐码 = **10**（构造函数 `mov dword [rbx+0x180], 0xa`）。
- **渲染链**（单行/多行共用）：
  ```
  行基点 = 旋转矩阵(基准宽度 + 文字旋转角) × (锚点 + Align2Base 按对齐码的平移量)
  ```
  `TDbText::Align2Base @ 0x1c399000` / `Base2Align @ 0x1c399160` 互为逆运算；
  `TGGiExplodeDrawBase::Align2Base @ 0x1c4d9860` 按对齐码做纯平移（13 分支 switch，
  跳表 0x1c4d9a10，常量池 0x1c6ac940 = {0.5, 1.0, π/2, 2π}）；
  `TADSGePoint3d::GetRotationMatrix @ 0x1c489e20` 生成 3×3 旋转矩阵。
- **对齐码 0..14 → horz/vert 映射**（`GetTextAlignment @ 0x1c4d9f80` / `0x1c4da010`，无名字表，
  编译期常量）：低字节 horz（0 左/1 中/2 右）、高字节 vert（1 下/2 中/3 上），打包 `0xVHH`。
  例：0→0x300、7→0x101、10→0x001。
- **工程含义**：`extract_text_v9` 现在只取锚点坐标（`fixed[0]`+`tail[1]÷2^39`）当文字位置，
  但**没做对齐码平移**——这就是文字「看似坐标对、渲染仍错位」的根因。要正确渲染，需读
  对齐码（+0x180 sys25 / +0x188 sys24）并按 Align2Base 平移。

### 13.3 Layout2Wcs / Wcs2Layout 是坐标变换（纠正旧结论）

- 旧记忆「Layout2Wcs 不是坐标变换、是布局类型 GUID 编码」**只对了一半**——`Layout2Wcs`
  有**两个重载**：查 GUID 表那个（0x1c49ff30）确实是编码；但真正的**坐标换算重载**
  `TEntityBase::Layout2Wcs @ 0x1c49dd20` / `Wcs2Layout @ 0x1c4a16a0` 做布局↔WCS 坐标系换算。
- **绘制前先走 `Layout2Wcs` 换算坐标系，再走 `Align2Base → GetRotationMatrix → Base2Align`**。
  这就是「布局坐标（fixed[0]+tail÷2^39）→ 模型空间 WCS」缺失的那一环。

### 13.4 多行文字排版（页宽/行距/行数）

- `TDbMText::GetTextLines @ 0x1c39ead0` 算行数：页宽（+0x198）×`GetWallHeight` 或本身、
  行距（+0x1a0）、字高共同决定换行（`0x0a` 强制断行；超宽时标点/空格允许悬挂）。
- **区域高度** = `n·字高 + (n−1)·行距`（`GetExtents @ 0x1c39d260`）；宽度 = 页宽。
- **逐行下移**：第 1 行基线 = 锚点 + polar(ang−π/2, 字高)；第 n 行 = 第 n−1 行 + (字高+行距)。
- **两个编辑夹点**（`subGetGripPoints @ 0x1c3a6970`）：夹点 1 = 锚点（左上角）；夹点 2 =
  `acutPolar(锚点, Layout2Wcs(旋转), 页宽)`（右上角，沿旋转方向走一个页宽）。左夹点拖拽平移，
  右夹点拖拽改页宽（`sqrt(dx²+dy²)` 归一化）。

### 13.5 序列化（印证 12.4 节，偏移并记）

`TDbText::dwgOutFields @ 0x1c3a6270`（sys25）：`TDbEntity::dwgOutFields → TDWriteString(内容)
→ TDWritePoint3d(锚点) → TDWriteItem(字高) → TDWriteItem(旋转) → TDWriteItem(对齐)`。
`TDWritePoint3d` 走 `AcDbDwgFiler` 虚接口 `+0x1b0` 的 `writePoint3d`（非裸写 double），与
12.4 节 `readPoint3d`（vtable 0x1a8）对称。`TDbMText::dwgInFields @ 0x1c3a5e20` 先调
`TDbText::dwgInFields @ 0x1c3a5f10` 再读页宽/行距。

### 13.6 后续方向

`extract_text_v9` 要正确渲染，需补两块：① 读对齐码并做 Align2Base 平移；② 用
`Layout2Wcs`（0x1c49dd20 sys25）把布局坐标换算到 WCS。这两块 + 12.4 节的「位置点 bit offset
精确值」三者齐了，天正文字定位才算闭环。

## 第 14 节：文字内容 + 特殊符号 + 符号类实体字段结构（2026-12-07 静态反汇编定论）

> 函数地址以 sys24（用户实际 AutoCAD 2022，image base 0x1c000000）为准。「版本>15 走
> TDWriteItem@TgDataEncrypt 加密(text流)」是符号类字段序列化的共性。

### 14.1 文字内容 + 特殊符号 + 控制码（TDbText/TDbMText）

- **this 偏移基准**：`ExplodeOrDraw2d@TDbText`=0x1c39c850，**this = TDbText_base + 0x18**
  （入口 `rcx-=0x18`，后续 GetCenter/Align2Base/GetTextParts 全传 `this-0x18`）。
  故 Frida 读 this+0x158 = TDbText_base+0x170 = **height（字高）**。
- **内容字段 = TDbText_base + 0x150 = TACString**（`GetTextParts@TDbText`=0x1c3a09e0，
  `??BTACString@@QEAAPEADXZ` 取 ANSI 字符串）。样式ID = +0x180。
- **特殊符号**（GetTextParts 里 CString::Replace，仅字体==TGGj 时）：
  `^1~^9` ↔ `%%150~%%158` → **U+E000~U+E008**（9 字形）。
- **格式控制码**（`TTextParser::GetNext`=0x1c39f360，'^' 前缀成对 strstr 找结束）：
  `^L`/`^U`→status3、`^C`→status7、`^X`→status9、`^S`→status10、普通`^X`→status6、
  普通文字→status8、换行→status5。

### 14.2 符号类基类 TDbSymbWithText（10 类共享）

dwgOutFields=0x1c385e10，字段写入 sub_1c385e44，序列化顺序：
+0x150 样式ID(硬指针) → +0x158 height(double) → +0x160 rotation(double) →
+0x168 关联对象(硬指针) → +0x170 alignment(ushort)。

### 14.3 符号子类字段（内容=TACString、几何=TGGePoly2D/TEdgeCompData、位置=Point2d/3）

| 子类 | 文字 TACString | 几何 | 位置 |
|---|---|---|---|
| 做法引注 Composing | +0x1b0 | +0x1b8大数÷2^36 + 0x180/0x198 Point2d | — |
| 引注 MultiLeader | +0x1f0/+0x1f8 | +0x1a0 TEdgeCompData(折线) | +0x240/+0x258 Point3d |
| 标高 Elevation | +0x198 | +0x180 Point2d | +0x1c0/+0x1e8 Point2d |
| 箭头 Arrow | +0x210/+0x250 | +0x180 TGGePoly2D | +0x218/+0x258 Point3d |
| 坐标 Coord | +0x200 | +0x180/0x198/0x1b0/0x1e0 Point2d | — |
| 图纸索引 DrawingIndex | +0x1a8/0x1b0/0x1c8 | +0x178 Point2d | +0x1c0 硬指针 |
| 索引指针 IndexPointer | +0x1d8/0x1e0/0x1c8/0x1d0 + 列表 | +0x280 TGGePoly2D | — |
| 修改 Modi | +0x220 + 8×TACString | +0x178 TGGePoly2D | +0x228 Point3d |
| 剖面 Section | +0x218/0x280 | +0x180 TEdgeCompData(界线) | +0x220/0x238/0x250/0x268 Point2d |

### 14.4 尺寸标注 TDbDimension2 + 表格 TDbSheet

- **尺寸标注**（dwgOutFields=0x1c28f480，字段写入 sub_1c28f4b4）：
  +0x150 Point3d、+0x168 double半径、+0x170 double缩放、+0x178/+0x180 double角度(IsAngular)、
  +0x188 硬指针样式、+0x190 TEdgeCompData尺寸界线点、+0x1d0 TEdgeCompData尺寸线(标志&2)、
  **+0x220 TEdgeCompData尺寸文字(ushort+TACString,标志&4)**、+0x210 软指针(IsBind)、
  +0x260 TEdgeCompData关联点(IsAssociate)。
- **表格**（dwgOutFields=0x1c2b67f0，字段写入 sub_1c2b6821）：
  +0x150 TGridStyle、+0x188/+0x1a0/+0x1b8 TDividerStyle×3、+0x1d0 TSheetTitle、
  +0x258 列列表、+0x298 行列表、+0x2d8 合并列表、+0x318 TGridCell数组(列×行,每个0x50B)、
  +0x330 Point3d表位置、+0x320/+0x348 double、+0x328/+0x350 byte。
- **子对象序列化（版本≥16，2026-12-11 全逆清，静态定论）**：
  - TGridStyle(0x1c2b70d0) = flag byte + [bit0:byte@4][bit1:byte@8][bit2:hardpointer@0x10→main流][bit3:ushort@0x18][bit4:byte@0x1a][bit5:double@0x20行距因子][bit6:double@0x28字高] + byte@0x30。
  - TDividerStyle(0x1c2b6cb0) = type byte + [type==1: ushort@4 + hardpointer@8→main流 + double@0x10分隔线位置(>1e14大数,÷2^36=米)]。
  - TSheetColumn(0x1c2b7310) = TGridStyle + TDividerStyle(+0x38) + byte@0x50 + **double@0x58列宽**。
  - TSheetRow(0x1c2b7400) = TDividerStyle + byte@0x18 + **double@0x20行高** + byte@0x28。
  - TSheetTitle(0x1c2b74f0) = TSheetRow(基类) + TGridCell(+0x30) + byte@0x80。
  - TGridCell(0x1c2b6dc0) = TDWriteItem(ushort,合并范围索引) + [==0: TGridStyle + TDWriteString文字@0x38] + hardpointer@0x48→main流。
  - **hardpointer 一律写 main 流**（TDWriteItem(hardpointer)@0x1c4ae8f0 仅转调 vtable 0x90 writeHardPointerId），不在 tail text 流。
- **⚠️ tail 静态反序列化无解（2026-12-11 定性）**：序列化代码明确「assoc_guid 后第一个加密字段 = byte@+0x120(byte,0x1c49cdb8 `0F B6 byte ptr`) + TGridStyle flag(byte)」，但实测 tail[0]="503"/tail[1]="72614" 是 3/5 字节整数(>255)，全 tail 无 1-2 字节字段，且 "%d"(0x1c6e6f00) 无法产生 "028"/"004" 前导零。加密核心 sub_1c52cad0 已确认「无补零、无字段合并」（XOR+Base-26）。→ 此图纸 TDbSheet text 流与 sys24 静态结构不一致（疑图纸用不同天正版本保存），列宽/行高精确下标**必须靠 Frida 动态读 GetColumnWidth/GetRowHeight**（RVA 0x2ae5d0/0x2aec20）。

### 14.5 共性规律（加速后续逆向）

- 所有符号类 dwgOutFields 都「函数头调基类 → 截断在首间接调用 → 字段写入在 sub_<addr+0x34>」。
- 版本>15 全部走 TDWriteItem@TgDataEncrypt(加密 text流)，类型 r8=this+0x120 字节。
- 文字内容一律 TACString 经 TDWriteString(明文) 写 text 流；几何 TGGePoly2D 用 WritePoly2D。

### 14.6 对齐码枚举（文字渲染钥匙，2026-12-13）

- **GetShowExtents@TDbMText(0x1c39e470)** 的对齐码 switch（native_function_study 伪代码，sys25）：
  - `GetAlignment` 返回 TextAlignment 枚举（读 `[rbx+0x180]`），`alignment - 10` 分 case：
    - **10** = 位置点原样（左对齐，位置点 = 左边界）
    - **11** = 位置点 + (位置点X − 宽度) × 法向 × 0.5（右对齐）
    - **12** = 位置点 + (位置点X − 宽度) × 法向 × 1.0（居中）
    - **14** = 位置点原样（同 10，左对齐）
  - 位置点 = `[rbx+0x150/0x158/0x160]`，宽度 = GetShowWidth，法向 = 垂直文字方向。
  - 缩放常量 `0x1c6ac940 = 0.5`（f64，case 11 的 ×0.5）。
  - 末尾：位置点+宽度 → TGGeRectAngle → AsPoly2D → TransformBy(旋转矩阵)。
- **落地 draw.rs（HEAD 8faf1ca0）**：`10/14→HAlign::Left、11→Right、12→Center`，垂直固定 `VAlign::Top`（GetShowExtents 只有水平对齐 switch，无垂直）。
- **对齐码读取的两个障碍**：①报存格式 type38 proxy graphics **丢失对齐码**（对齐码是实体字段 `[rbx+0x180]`，不进 type38 payload）→ 报存只能默认左对齐；②真正格式对齐码在 tail[3]，但 tail 切分错位（实测 `"472"`>255 非 byte）→ 需 Frida 动态读 `[rbx+0x180]` 验证枚举 + 定 tail 真实 offset。
- 证据：ev_008f64af（GetShowExtents 伪代码）/ ev_c059bff5（0x1c6ac940=0.5）；finding fnd_1。

### 14.7 标高符号 TDbSymbElevation 几何（2026-12-13）

- **几何字段（getter 逆向）**：
  - 三角形顶点 = Point2d `[+0x178]`（测量点/直角顶点，GetVertexes `r14=rcx+0x178`）
  - 基线长度 = double `[+0x1a8]`（GetBaseLen@0x1c3599b0，edx==0 时 ×扇形 GetEndAngle）
  - 引线长度 = double `[+0x1a0]`（GetLeaderLen@0x1c360ff0，if 标志 `[+0x170]&8`）
  - 标志 = byte `[+0x170]`（bit2=HasBaseLine、bit3=HasLeader）
- **三角形是扇形几何**（TGGeSector）：基线长度=扇形半径×角度，**不是字高×2.5 硬编码**；测量点=顶点 `[+0x178]`，**不是文字位置**。
- **序列化顺序**（dwgOutFields@0x1c382d20，版本>15 加密分支）：①byte标志[+0x170] ②顶点Point2d[+0x178](2 double) ③文字[+0x190]TACString(明文=标高数值/注释) ④double[+0x198] ⑤[if&4]基线[+0x1a8] ⑥[if&8]引线[+0x1a0] ⑦double[+0x1b0] ⑧byte[+0x1d0] ⑨Point2d[+0x1b8] ⑩Point2d[+0x1e0] ⑪文字[+0x1d8](明文) ⑫byte[+0x1f8](版本>8)。
- **待落地**：draw.rs 标高三角形改用顶点[+0x178]+基线[+0x1a8]，引线用[+0x1a0]；字段值 tail 切分错位，需 Frida 动态读 [+0x178]/[+0x1a8]/[+0x1a0]/[+0x170]。
- 证据：ev_dcb45c5b(4 getter) / ev_cc968c34(dwgOutFields)。
