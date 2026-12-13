# 天正 T30 DWG 编码规范（sys24x64/tch_kernal.arx）

> 逆向来源：`C:\Tangent\TArchT30V1\sys24x64\tch_kernal.arx`（sha256 `9b45ddea…`，ImageBase `0x1c000000`）。
> 方法：Frida 动态（acad.exe 提权 attach）+ Craft Anything Ghidra 伪代码（`native_function_study`）。
> 本文档是 CADCraft 重构天正反序列化器的唯一依据。

## 1. 总览：统一框架

天正 T30 不是「每个实体一套格式」，而是一套**统一框架**：

```
实体 dwgInFields(this, filer):
    TDbCurveEntity::dwgInFields(this, filer)
        ├─ AcDbEntity::dwgInFields(this, filer)          // AutoCAD 基类（acdb）
        └─ TEntityBase::DwgInFields(this + 0x18, filer)   // 天正基类骨架（本文核心）
    + 派生类自身字段（逐个实体逆）
```

所有字段读写走 **`TgDataEncrypt` 加密读函数族**（见 §4），按版本门控分流。

## 2. 继承链与 this 调整

- `TDbCurveEntity::dwgInFields` = `0x1c4a4220`，伪代码：
  ```c
  TDbCurveEntity::dwgInFields(this, filer) {
      assertWriteEnabled(this, 1);
      AcDbEntity::dwgInFields(this, filer);           // this 不变
      if (ok) TEntityBase::DwgInFields(this + 0x18, filer);  // TEntityBase 子对象在 +0x18
  }
  ```
- **多重继承**：`实体 → AcDbEntity(偏移0) + TEntityBase(偏移+0x18)`。
- `TEntityBase::DwgInFields` = `0x1c49c420`。

## 3. TEntityBase 基类序列化骨架

`TEntityBase::DwgInFields(this, filer)`（版本 `arg_48` = 第一个 `readByte`，版本 ≥14 返回 0x12d）：

| 顺序 | 字段 | offset | 读取方式 |
|---|---|---|---|
| 1 | 版本 byte | — | `filer.readByte` (vtable 0x158) |
| 2 | 固定 double ×2 | `+0x08`, `+0x10` | 版本≤8 明文 `readDouble(0x188)`；版本9-13 `TDReadDouble` |
| 3 | 软指针列表 | `+0x20`, `+0x60` | `TDPtrList<D>`，先读 byte 标志，bit0/bit1 各控制一个列表 |
| 4 | 字段容器 | `+0xa0` | `TEntityFields::DwgIn`（版本>4） |
| 5 | XDataMap | `+0xd0` | 虚函数 `[vtable+0x20]`（版本>5） |
| 6 | GUID 字符串 | `+0x118` | `filer.readString` (vtable 0xc0)（版本>7） |
| 7 | 标志 byte | `+0x120` | 版本≤9 置 0；版本>9 `TDReadItem` |
| 8 | 版本标志 | `+0x108` | 版本≤8 置 0；版本9-13 读加密串 + `Layout2Wcs` 转换 |

软指针列表：读 byte 标志 → bit0 控制 `+0x20`（`TDPtrList<D>` 的 `Append`）、bit1 控制 `+0x60`；每个元素读 count（版本>6 时 count += 0xfb），循环 `TDReadItem(...AcDbSoftPointerId...)` + `Append`。

## 4. 加密读函数族 TgDataEncrypt（通用读写层）

全部同构，签名 `TDRead*(int version, int flag, AcDbDwgFiler*, T* out)`：

| 函数 | 地址 | 类型 |
|---|---|---|
| TDReadBool | 0x1c4ad180 | bool |
| TDReadBoolean | 0x1c4ad2a0 | bool |
| TDReadDouble | 0x1c4ad4a0 | double |
| TDReadInt16 | 0x1c4ad5e0 | short |
| TDReadInt32 | 0x1c4ad700 | int |
| TDReadInt64 | 0x1c4ad820 | long |
| TDReadInt8 | 0x1c4ad940 | char |
| TDReadItem(byte) | 0x1c4ada60 | unsigned char |
| TDReadItem(ushort) | 0x1c4adb80 | unsigned short |
| TDReadItem(uint) | 0x1c4adca0 | unsigned int |
| TDReadUInt64 | 0x1c4ae100 | uint64 |

**统一模板**（以 TDReadDouble 为例）：
```c
TDReadDouble(version, flag, filer, out) {
    if (version >= 16) {
        TWCString s;  filer->readString(0xc0, &s);   // 读 text 流加密字符串
        // 解密 → sub_1c4ae220(version, flag, 解密串, out) → _wtof → *out
    } else {
        filer->readDouble(0x188, out);               // main 流明文 BD
    }
}
```

- **版本门控**：`version >= 16` 加密（readString 0xc0 + 解密），`< 16` 明文（对应 filer vtable 槽）。
- 解析转换 `sub_1c4ae220`(0x1c4ae220)：`std::from_chars` 类库（sub_1c52c5c0/sub_1c52c8f0）把解密后的 ASCII 数字字符串转数值。

## 5. filer vtable 槽位 = acadrust DwgBitReader 映射

| 槽 | 方法 | acadrust 对应 |
|---|---|---|
| 0xc0 | readString | `read_variable_text` |
| 0x148 | readInt16 | `read_short` |
| 0x158 | readByte | `read_byte` |
| 0x180 | readShort | — |
| 0x188 | readDouble | `read_bit_double` |
| 0x1a8 | readPoint3d | 读 3×double |
| 0x1d8 | readPoint3d 变体 | — |

## 6. 加密算法

- **V8**（老版/测试文件）：XOR `0x05` + Base-26（偏移 `0x18B`）。
- **V9**（真正天正格式）：Base-26 偏移 `0xD0`，**无 XOR**。每字节 → 两个 code unit `0xD0..0xE9`（c0*26+c1）。
- 报存格式老版：XOR `0x03` + Base-26（偏移 `0x199`）。

## 7. 实体清单（建筑 tch_kernal.arx，48+ 类，继承 TDbCurveEntity）

| 实体 | dwgInFields | 实体 | dwgInFields |
|---|---|---|---|
| TDbWall | 0x1c1db700 | TDbColumn | 0x1c0eca30 |
| TDbText | 0x1c3a7520 | TDbDimension2 | 0x1c28e060 |
| TDbDimension | 0x1c28e9d0 | TDbRadiusDim | 0x1c28f240 |
| TDbSheet | 0x1c2b5740 | TDbOpening | 0x1c2e3110 |
| TDbOpeningSlot | 0x1c2f5270 | TDbBaseWall | 0x1c0e0760 |
| TDbSlab | 0x1c31ab40 | TDbVertSlab | 0x1c3abf60 |
| TDbSpace | 0x1c328af0 | TDbStair | 0x1c442ef0 |
| TDbMultiStair | 0x1c3f4e30 | TDbStep | 0x1c332050 |
| TDbAscent | 0x1c220600 | TDbSection | 0x1c115050 |
| TDbSymbWithText | 0x1c382fc0 | TDbSymbCut | 0x1c3805a0 |
| TDbSymbNorthThumb | 0x1c382330 | TDbSymbRupture | 0x1c3825d0 |
| TDbSymbSymmetry | 0x1c382e20 | TDbAxisLabelSet | 0x1c2347a0 |
| TDbCamera | 0x1c24b900 | TDbDormer | 0x1c2a23a0 |
| TDbLandform | 0x1c2bea80 | TDbRect | 0x1c312890 |
| TDbRegion | 0x1c3b55f0 | TDbEvacuationPath | 0x1c00eda0 |
| TDbFloorRect | 0x1c01b750 | TDbEdgeComp | 0x1c0f63a0 |
| TDbDrawingName | 0x1c2a6850 | TDbStruEntityBase | 0x1c14fc90 |
| TDbPolyPathEnt | 0x1c309d50 | TDbPolyCurveEnt | 0x1c50fcc0 |
| TDbSlope | 0x1c31f690 | TDbWallPatch | 0x1c1e6c80 |
| TDbSectionPathSign | 0x1c118c60 | … | … |

> 另有标注/标高/符号等继承不同基类（TDbMText/TDbSymbElevation 等）待枚举。

## 8. 已坐实的字段 offset（Frida 动态实测）

### 表格 TDbSheet
- 列宽 = `TSheetColumn +0x58`（double 图纸单位，×100=mm）
- 行高 = `TSheetRow +0x20`（double 图纸单位）
- 对齐：`GetCellHorMode=1`=kTextCenter、`GetCellVerMode=2`=kTextVertMid（居中）
- 表位置 `GetLocation` = main 流 writePoint3d

### 文字 TDbText
- 对齐码 = `[TDbText+0x188]`（int，`GetAlignment` = `mov eax,[rcx+0x188]`）
- 字高 = `GetHeight`(参数 H)

### 标高 TDbSymbElevation（相对 TEntityBase 子对象）
- `+0x170` = 标高数值(mm)、`+0x188` = 字高、`+0x190` = 基线基础值(7.0)、`+0x1a0` = 引线长度(-1000=无引线)

## 9. 下一步（逐实体逆向）

每个实体：`native_function_study(dwgInFields)` → 识别 `TDRead*` 调用（字段类型）+ `filer.read*` 调用（明文字段）+ offset → 填字段清单表。目标：覆盖全部 96+ 实体类，形成完整字段字典。

## 10. TDbWall（墙）字段序列（0x1c1db700，149 调用已提取）

按序列化顺序（从 callees 提取，offset 待补）：

```
基类 TDbCurveEntity::dwgInFields
→ TDReadItem(Point3d 0x1c4adec0)  墙起点
→ GetBulge(曲线段凸度)
→ TDReadItem(Point3d)              墙终点
→ TDReadDouble                     墙高
→ TDReadItem(uint)                 顶点数
→ TDReadDouble ×3                  尺寸
→ SetBulge(凸度写回)
→ TDReadItem(SoftPointerId) ×6    关联对象软指针
→ TDReadItem(byte)                 标志
→ TGGePoly2D + ReadPoly2D          截面轮廓多边形
→ TDReadItem(ushort)
→ TDReadItem(SoftPointerId)
→ TDReadItem(byte) + init
→ TDReadDouble ×5                  墙厚/偏移等
→ TDReadHardPointerId ×4           样式/图层硬指针
→ TDReadItem(SoftPointerId) ×2
→ TDReadBool
→ TWCString                        填充材料名
→ TDReadDouble
→ …（共 149 调用）
```

**字段提取规则**：每个 `TDRead*@TgDataEncrypt` 调用 = 一个字段，类型由函数名定（Double→f64、Item(byte/ushort/uint)→u8/u16/u32、Int8/16/32/64、Bool→bool、HardPointerId/SoftPointerId→句柄、Item(Point3d)→3×f64、Item(AcDbSoftPointerId)→句柄）。offset 由伪代码的 `lea r9, [this+N]` 参数定。

## 11. 核心实体字段字典（Frida 汇编精确提取）

### TDbText（文字，0x1c3a7520，版本门控）
| offset | 类型 | 字段 |
|---|---|---|
| +0x150 | TACString(5fe470) | 文字内容 |
| +0x158 | Point3d(0xa9dec0) | 位置点 |
| +0x170 | double(0xa9d4a0) | 字高 |
| +0x178 | double(0xa9d4a0) | 旋转角 |
| +0x180 | HardPointerId(0xa9d5d0) | 样式ID |
| +0x18c | byte(0xa9da60) | 标志 |
| +0x190 | SoftPointerId(0xa9de60) | 关联软指针 |
| +0x198 | SoftPointerId(0xa9de60) | 关联软指针 |

> 对齐码 `+0x188`（GetAlignment 读 `[rcx+0x188]`）不在 dwgInFields 固定字段，在字段容器 TEntityFields 里。

### TDbColumn（柱，0x1c0eca30，版本 ≤10）
| offset | 类型 | 字段 |
|---|---|---|
| — | Point3d(0xa9dec0) | 柱位置点 |
| +0x1f0 | double(0xa9d4a0) | 柱高 |
| — | byte(0xa9da60) ×3 | 标志 |
| — | SoftPointerId(0xa9de60) | 关联软指针 |
| +0x318 | ushort(0xa9db80) | 截面参数 |
| +0x320 | HardPointerId(0xa9d5d0) | 硬指针 |

> 加密读函数地址映射：0xa9d4a0=TDReadDouble、0xa9da60=TDReadItem(byte)、0xa9db80=TDReadItem(ushort)、0xa9dca0=TDReadItem(uint)、0xa9dec0=TDReadItem(Point3d)、0xa9de60=TDReadItem(SoftPointerId)、0xa9d5d0=TDReadHardPointerId、0xa9de70=TDReadItem(Point2d)、0xa9e220=解析转换、0x5fe470=读TACString。

### TDbSymbElevation（标高，0x1c380b30，继承 TDbSymbWithText）
| 顺序 | 类型 | 字段 |
|---|---|---|
| 1 | byte(TDReadItem) | 标志（bit2=HasBaseLine, bit3=HasLeader） |
| 2 | Point2d(TDReadItem 0xa9de70) | 顶点/测量点 |
| 3 | double ×4(TDReadDouble) | 基线长度、引线长度、几何参数 |
| 4 | byte(TDReadItem) | 标志 |
| 5 | Point2d ×2(TDReadItem) | ECS 原点/方向 |
| — | 后处理 | SetTextPoint/SetStandard/SetAtLineSide/SetArchElev/SetUpDownTextElev/Change2T9ElevText 推导文字位置与格式 |

### TDbDimension2（尺寸标注，0x1c28e060，93 调用）
| 顺序 | 类型 | 字段 |
|---|---|---|
| 1 | Point3d(TDReadItem 0xa9dec0) | 尺寸起点 |
| 2 | double(TDReadDouble) | 尺寸值 |
| 3 | double(TDReadDouble) + GetEndAngle | 扇形角度 |
| 4 | double → SetRealDist2DimLine | 尺寸线距离 |
| 5 | HardPointerId | 尺寸样式(InitDimStyle) |
| 6 | ushort(TDReadItem) + double + TDPtrList | 关联列表 |
| 7 | Point2d(TDReadItem) | 点 |
| 8 | TWCString | 尺寸文字 |
| 9 | SoftPointerId | 软指针 |
| 10 | double ×N（IsAngular 分支） | 角度/线性参数 |

### TDbOpening（门窗，0x1c2e3110，135 调用）
| 顺序 | 类型 | 字段 |
|---|---|---|
| 1 | Point3d | 门窗位置 |
| 2 | double ×4 | 宽/高/离地高/其他尺寸 |
| 3 | byte ×2 + double | 标志/尺寸 |
| 4 | HardPointerId ×2 | 样式 |
| 5 | Point3d + SoftPointerId + ushort | 第二位置/关联 |
| 6 | XBayWindow::dwgInFields | 飘窗子对象 |
| 7 | TDPtrList<TAecSpaceWall> | 关联墙体列表 |
| 8 | HardPointerId ×5 | 样式/图层 |
| 9 | double ×4 + ushort + Point2d ×2 | 几何参数 |
| 10 | TGGeCurveSegment | 门窗几何曲线段 |
| 11 | Int32 + ushort + bool | 类型/标志 |
| 12 | TWCString | 门窗编号文字 |
| 13 | double ×5 + SoftPointerId + Int32 + Point3d + HardPointerId | 尺寸标注/编号位置 |

> 门窗编号（如「FM乙1022」）在 TWCString 字段（序列化文字，非 type38 图元）。

> **⚠️ Ghidra tail-call 边界陷阱**：部分实体（TDbColumn 版本≤10、TDbRadiusDim 版本≤2）的 dwgInFields 版本门控后 `jmp` 到字段主体（tail call 优化），Ghidra 把函数边界截断在版本门控处，callees 只显示前 ~30 条指令。这些实体需 Frida 读完整汇编补齐（`frida_disasm.py`，但 acad.exe 关闭时不可用）。正常模式实体（TDbWall/TDbOpening/TDbSymbElevation/TDbDimension2）callees 完整。

## 12. 实体字段字典（批量逆出，Agent 并行）

**通用子函数**：`sub_1c00e470`=读 TWCString（160 处调用）、`sub_1c018660`/`sub_1c018280`=容器清空/追加、`sub_1c04e590`/`sub_1c016fd0`=列表重置。版本字节读法：多数 `filer.readByte(0x158)`、TDbSection 用 `readInt(0x108)`、TDbDrawingName 用 `readShort(0x118)`。加密密钥来自全局 `*(u32*)0x1c98de6c`。

### TDbBaseWall（墙基类，0x1c0e0760，版本≤2）
`+0x1d0`Point3d起点 / `+0x1e8`Point3d终点 / `+0x200`f64凸度Bulge / `+0x1c8`u8承重Weight / `+0x208`f64左墙厚 / `+0x210`f64右墙厚 / 6个软指针容器(`+0x150/+0x168/+0x180/+0x198/+0x1b0/+0x218`)

### TDbSlab（板，0x1c31ab40，版本≤3）
`+0x220`f64板厚 / `+0x228`u32类型 / `+0x150`ReadPoly2D外轮廓 / `+0x1e0`洞口列表(u16 count+ReadPoly2D[]) / `+0x248`Vector3d法向量

### TDbVertSlab（竖板，0x1c3abf60，版本≤2）
`+0x150`/`+0x168`Point3d起终点 / `+0x180`f64板厚 / `+0x188`/`+0x190`f64 / `+0x198`u8标志

### TDbSpace（房间，0x1c328af0，版本≤9）
`+0x150`u16类型 / `+0x158`Point3d位置 / `+0x170`string房间名 / `+0x178`string编号 / `+0x180..0x1c8`f64×10面积周长净高 / `+0x1d0`ReadPoly2D轮廓 / `+0x2b0`HardPointerId样式 / `+0x2e0`软指针列表 / 大量string+double

### TDbStair（楼梯，0x1c442ef0，版本≤4）
`+0x150`u16踏步数 / `+0x158`f64踏步高 / `+0x160`f64踏步宽 / `+0x168`f64 / `+0x170`u8标志 / `+0x190`u32楼梯类型 / `+0x1b0/+0x1b8`HardPointerId

### TDbMultiStair（多跑楼梯，0x1c3f4e30，版本≤5）
`+0x150`u32标志 / `+0x158`Point2d列表(踏步) / `+0x1e8..0x238`f64×11 / `+0x250..0x268`HardPointerId×4 / `+0x278`字节数组列表

### TDbAscent（坡道，0x1c220600，版本≤2）
`+0x170`Point3d位置 / `+0x188`f64高度坡度 / `+0x190`u8标志 / `+0x150/+0x158/+0x160/+0x168`f64×4

### TDbSection（剖面，0x1c115050，版本≤2）
`+0x150`string剖切编号 / `+0x160/+0x168`f64位置 / `+0x170`Point3d / `+0x190`剖切段记录数组(i32 count+记录[] 每条0x110) / `+0x1c8`string名称 / `+0x1d8/+0x1f0`Point3d起止

### TDbAxisLabelSet（轴号，0x1c2347a0，版本≤7）
`+0x150`u16轴号起始 / `+0x160/+0x178`Point2d起终点 / `+0x158`f64弧轴凸度 / `+0x1a0`轴号记录列表(每条0x38: flag+string+f64+可选f64×4) / `+0x200/+0x208`HardPointerId / `+0x1e0..0x1f8`f64×4

### TDbDrawingName（图名，0x1c2a6850，版本>3）
`+0x150`Point3d位置 / `+0x168`string图名 / `+0x170`string图号 / `+0x178..0x198`f64×5 / `+0x1a0/+0x1a8`HardPointerId / `+0x1b0`bool / `+0x1c0`Point3d

### TDbDimension（尺寸标注，0x1c28e9d0，版本≤4）
`+0x150`Point3d定义点 / `+0x168/+0x170`f64尺寸值 / `+0x188`HardPointerId样式 / `+0x190`double列表 / `+0x218`u16标志 / `+0x1d0`点数组 / `+0x220`字符串数组 / `+0x210`SoftPointerId / `+0x178/+0x180`f64角度附加

### TDbEdgeComp（边缘构件，0x1c0f63a0，版本≤2）
`+0x200`Point3d基点 / `+0x218`Poly2D轮廓 / `+0x2a8`f64厚度 / `+0x2b8`u32类型 / `+0x2c0`Poly2D轮廓2 / `+0x368/+0x350`Point3d / `+0x380`f64 / `+0x388`string文字 / `+0x390`HardPointerId / `+0x3f8`EdgeColInfo数组

### TDbLandform（地形，0x1c2bea80，版本≤3）
`+0x150`Poly2D地形轮廓 / f64标高→SetElevation / `+0x1e0`嵌套轮廓列表 / `+0x220/+0x228`f64 / `+0x230/+0x232`u16 / `+0x234`u32

### TDbPolyCurveEnt（多段曲线实体，0x1c50fcc0，版本≤1）
`+0x150`SoftPointerId / `+0x158`点列表(Point3d+double) / bool→SetCurGrip夹点 / `+0x1e8`Vector3d方向

### TDbOpeningSlot（门窗槽，0x1c2f5270，版本≤3）
`+0x150`点列表 / `+0x1e0`SoftPointerId / `+0x1e8/+0x1ec/+0x1f0`enum / `+0x1f4`bool / `+0x1f8..0x248`f64×11尺寸 / `+0x250`u16 / `+0x252`u16 / `+0x258/+0x260`HardPointerId

### TDbSectionPathSign（剖面路径符号，0x1c118c60，版本≤2）
`+0x158/+0x170`Point3d起终点 / `+0x188`Vector3d方向 / `+0x1b8`f64 / `+0x150`u32类型 / `+0x1d0/+0x1e8`Point3d / `+0x218`string文字 / `+0x1c0`剖面记录列表

### ⚠️ 15 个实体 dwgInFields 为空（关键发现）
以下实体反序列化**无自有字段**（只 `assertWriteEnabled → TDbCurveEntity::dwgInFields → 读版本≤3 否则 0x12d → 返回`），数据在基类 TDbCurveEntity 或 XData：

`TDbEvacuationPath(疏散路径)、TDbFloorRect(地面矩形)、TDbDormer(天窗)、TDbCamera(相机)、TDbWallPatch(墙补丁)、TDbPolyPathEnt(多段路径实体，基类)、TDbRegion(区域)、TDbStep(踏步)、TDbSlope(坡)、TDbSymbCut(剖切符号)、TDbSymbNorthThumb(指北针)、TDbSymbRupture(折断符号)、TDbSymbSymmetry(对称符号)、TDbSymbWithText(带文字符号，基类)、TDbStruEntityBase(结构实体基类，无版本门控)`

> 重构 CADCraft 时这些实体只需基类链，无需额外字段解析。

## 13. 符号类 + 结构类字段字典

### 符号类继承树（挂在 TDbSymbWithText 空基类下）
```
TDbSymbWithText(空) → TDbSymbArrow / Composing / Coord / DrawingIndex
                    / Elevation / IndexPointer / Modi / MultiLeader / Section
TDbInSight（独立，走原生 filer vtable，不用 TgDataEncrypt）
```

- **TDbSymbComposing**(0x1c37fdb0,≤4)——**做法引注/构成符号**：`+0x178`u8箭头样式 / `+0x1b0`str做法文字内容 / `+0x180/+0x198`pt2×2 / `+0x1b8/+0x1c0/+0x1c8/+0x1d0/+0x1d8/+0x1e8`f64×6 / `+0x1e0/+0x1f0`u8×2
- **TDbSymbDrawingIndex**(0x1c380760,≤3)——**图纸索引符号**：`+0x178`pt2 / `+0x190/+0x1a0/+0x1d0/+0x1d8/+0x1e0/+0x198`f64×6 / `+0x1a8/+0x1b0/+0x1c8`str×3 / `+0x1c0`hp文字样式 / `+0x1b8/+0x1b9`u8×2
- **TDbSymbArrow**(0x1c37fa00,≤7)：`+0x178`u32类型 / `+0x180`poly箭头多边形 / `+0x210`str主文字 / `+0x218`pt3文字位置 / `+0x230`f64比例 / `+0x238`u32 / `+0x240`f64 / `+0x248`bool / `+0x250`str第二文字 / `+0x258`pt3第二位置
- **TDbSymbCoord**(0x1c3801d0,≤7)：`+0x180/+0x198/+0x1b0`pt2原点/第二点/转向点 / `+0x1d0/+0x1d8`f64比例 / `+0x1e0`pt2文字点 / `+0x200`str文字
- **TDbSymbIndexPointer**(0x1c381030,≤5)：pt2×2 + f64×3 + str×4 + str[]列表×2 + poly轮廓 + hp线型
- **TDbSymbModi**(0x1c3817c0,≤4)：`+0x178`poly剖切线 / f64×2 + u8 + str + pt3 + poly[]列表 + str×5
- **TDbSymbMultiLeader**(0x1c381b70,≤7)：u32 + pt2 + f64 + u8 + str×2 + pt3[]引线点列表 + f64×3 + pt2 + pt3×2
- **TDbSymbSection**(0x1c382700,≤3)：u8 + f64 + pt2[]列表 + str×2 + pt2×4 + f64×4 + u16×2 + hp文字样式 + pt3[]列表
- **TDbInSight**(0x1c10c060)：原生 filer（u8类型 + str×2 + pt3 + f64×3 + u32 + u8 + 条件str×3）

### 结构类继承树（挂在 TDbStruEntityBase 空基类下，委托嵌套 TEntityBase@0x18）
```
TDbStruEntityBase(空) → ReinIndexDim / FloorSlab / Hanger / Hole / NodePoint
                      / PlainNumber / ReinBar(空) / SectStair / Stirrup
                      / SymbFocus / SymbInsitu / WColuSect
TDbBaseWall → TDbStruBeam（梁派生自墙基类！）
```

- **TDbStruBeam**(0x1c13bb30)：hp×18 + u16×2 + u8×5 + f64×10 + pt3 + str×4（截面/钢筋/材质/填充）
- **TDbStruFloorSlab**(0x1c158b00,≤3)：pt3[]边界(带高程) + f64×3 + u8×2 + u16 + str×3 + sp[]×3组 + hp×5
- **TDbStruHole**(0x1c15f530,≤4)：pt3[]边界 + pt3 + vec3 + f64多 + sp + str + hp + u8×2
- **TDbStruHanger**(0x1c15d600,≤3)：pt3 + hp + f64文字高 + vec3×2 + f64宽×2/比例 + str + u8×2
- **TDbStruStirrup**(0x1c187480,≤3)：pt3 + hp + f64 + vec3×2 + f64宽/比例 + str + u8×4
- **TDbStruNodePoint**(0x1c163ab0,≤2)：sp[] + hp×5 + u8类型/层 + str + pt3[]列表
- **TDbStruPlainNumber**(0x1c166ce0,≤2)：pt3×2 + hp + f64×2 + str + u8×2
- **TDbStruWColuSect**(0x1c1a2fd0,≤1)：f64×2 + pt3 + f64比例 + u16×2 + str×3
- **TDbStruSectStair**(0x1c17c090,≤3)：hp×2 + pt3×2 + u8 + f64×20截面参数 + sp×2 + f64×3 + str×2
- **TDbStruSymbFocus**(0x1c18e330,≤3)：hp + u16 + str×9 + pt3×3 + f64×5 + u8×4 + hp×2
- **TDbStruSymbInsitu**(0x1c192820,≤2)：pt3 + f64 + hp + vec3 + pt3 + f64 + u8×2 + u16 + str×7
- **TDbStruSelfBase**(0x1c17fe60,≤2)：poly截面 + pt3 + u8截面类型 + f64×5 + str + u32[]列表

> **关键**：结构类 v1 走属性字典（vtable 0x738/0x740/0x758/0x760/0x768/0x770 按名字 "Style"/"Text"/"COLOR"/"Width"/"Scale" 读），v2+ 走 TDRead* 显式 offset；两者对象内存布局一致，语义可从 v1 属性名对应。

**至此 tch_kernal.arx 建筑+结构+符号全部实体（约 60 类）字段字典摸清。**

## 14. 机电 + 其他 arx

### ⚠️ ImageBase 更正（各 arx 不同）
| arx | ImageBase |
|---|---|
| Tch_PipeBase.arx | **0x180000000** |
| tch_pipewire.arx / tch_elevation / tch_StruKernal | 0x1c000000 |

### 机电实体架构（PipeBase/PipeWire）
- 继承 `TDbInterfacesObj`（非 TEntityBase），字段容器 `+0xe8`=TDbXDataMap（字符串键如 "Thisid"/"PIPE_ARROW_LAYERID"），几何子对象 `+0x1a8`（管道/风管曲线）、`+0x168`（设备/管件接口）。
- 加密 key 固定取 `*(uint8_t*)(this+0x120)`。
- **大量几何叶实体「空字段」**（TDbECabletry/TDbHvacDuct/TDbDuct/TDbPipeFitting/TDbDuctElbow/TDbDuctTapered 等）：dwgInFields 只有版本门控+基类+委托几何子对象，数据在子对象里。

### 字段富集机电实体
- **TDbPipe**（管道段，0x1c0b2a00，≤4）：`+0x2d2`u16类型 / `+0x2d8`enum / `+0x2e0..0x2f8`f64×4起终点尺寸 / `+0x300`f64 / `+0x308`enum / `+0x318`enum / `+0x320`字符串数组 / `+0x338/+0x340`f64
- **TDbPipeValve**（阀，0x1c0d5ec0）：hp×2 + f64×6 + bool×2 + u8
- **TDbEquipment**（设备，0x1c046940）：hp×2 + pt3×2 + vec3 + f64×7 + bool×2 + u8 + char×3
- **TDbPipePrototype**（管道原型，0x1c1756b0）：u8×3 + pt3×2 + f64凸度 + sp×3 + hp×2 + 段属性
- **TDbUnderlyingSurface**（下垫面，0x1800838c0，≤1）：`+0x430`u8 / `+0x434`u16 / `+0x438`f64 / `+0x440`hp / `+0x448`u8 / `+0x450`f64 / `+0x460..0x488`str×6 / `+0x490`u16
- **TDbInterfaceRecord**（接口记录，0x18006ef70，≤4）：i32计数 + 循环{pt3×2 + vec3 + sp×2}

### tch_elevation.arx：无自有 TDb 实体（复用 tch_kernal 的 TDbEntity/TDbBlockInsert）

### tch_StruKernal.arx：用 CData/COBeam/COData 前缀（非 TDb，结构数据类）
- CData 系列 18 个（CDataBase/Floor/Slab/WallBeam/WallBody/WallCol/ReinFlr 等，0x1c005440~0x1c020e50）
- COBeam 系列 8 个（COBeamCnt/Floor/Project/Seg/Span 等，0x1c022340~0x1c02bcb0）
- 这些是结构专业的墙/柱/梁/板数据类，非天正图形实体，CADCraft 读图一般不需要。

## 15. 其余 arx 结论（整个 sys24x64 文件夹逆完）

| arx | 结论 |
|---|---|
| tch_annotate.arx | **无自有实体**，全 @thunk 导入 tch_kernal（标注实体 TDbText/TDbMText/TDbDimension 等在 kernal） |
| tch_interior.arx | **无自有实体**，复用 tch_kernal（TDbCurveMesh/TDbNetshelf/TDbOpeningSlot） |
| tch_structure.arx | **无本地序列化**，@thunk 导入 tch_kernal（TDbVertSlab/TDbWall） |
| tch_3dsolids.arx | **无本地序列化**，导入 tch_kernal（CSolidData/TDbLandform） |
| tch3_kernal.arx | 无实体类（小型工具模块） |
| tch_siteplan.arx | **10 实体有自有字段**（见下） |
| tch_pipewire.arx | **32 剩余实体字段**（见下） |

### tch_siteplan（场地，ImageBase 0x1c000000，无版本门控，走原生 filer vtable 非 TDRead*）
**读写槽位成对**（write=read+8）：0x108/0x110=i32、0x188/0x190=f64、0x198/0x1a0=Point2d、0x1a8/0x1b0=Point3d、0x1f8/0x200=i64。
- **TDbLayoutLegend**(0x1c057f50)：Point2d×5(+0x158/170/188/1a0/1d0) + i32×3(+0x150/154/210) + f64(+0x1e8) + Point2d(+0x1f0)
- **TDbRoadEntity**(0x1c05cc30)：f64(+0x150 路宽)
- **TDbArcRoadEntity**(0x1c05cb40)：Point2d×3(+0x158/168/178)
- **TDbLineRoadEntity**(0x1c05cbc0)：Point2d×2(+0x158/168)
- **TDbUnderGroundRamp**(0x1c05ece0)：i64×2(+0x158/160)
- 空字段：TDbParking/ParkingSpace/PlaceTree/ArcLandScapeEntity/LineLandScapeEntity

### tch_pipewire 剩余 32 实体（机电设备/标注）
- **TDbPipeAttachment**(0x1c008b50,≤2)：u8 + Point3d + Vector3d + 软指针
- **TDbAirLets**(0x1c00b740,≤2)：u8 + f64×5
- **TDbDoubleLinePipe**(0x1c01bf60,≤3)：u16 + f64×5 + 硬指针
- **TDbDoubleLinePipeReducer**(0x1c025b30,≤2)：f64×9 + Point3d + i16×2 + f64 + i16 + f64 + string
- **TDbFan**(0x1c04c650,≤2)：f64×4；**TDbFanCoil**/Pool/AirLets/WaterAllot 同构 f64×4~5
- **TDbFireExtinguisher**(0x1c04eb70)：**纯旧格式无加密**，string×2 + Point3d×2 + Vector3d + f64×4 + i32×5 + ObjectId×3 + u16 + u8
- **TDbFloorPipe**(0x1c06b4e0,≤5)：Point3d×2 + u16×2 + f64×5 + 版本>2 追加 f64×6+bool+u16；大量 GFD 扩展字段兜底
- **TDbPump**(0x1c0e9190,≤4)：f64×6 + string×4 + f64
- **TDbRadiator**(0x1c0effe0,≤4)：Point3d×2 + f64×5 + bool×2 + u8×3 + f64×2 + 硬指针 + 版本>1 追加 f64×4+string×2+u8 + 版本>3 追加 u16×2+string×2
- **TDbSumpPit**(0x1c0fed60,≤1)：Point3d + u8×5 + bool×5 + f64×21 + 硬指针×6 + string×4 + 数组×2 + u16
- **TDbWaterTank**(0x1c14a750,≤3)：Point3d×7 + bool×2 + u8×4 + f64×12 + 硬指针×2 + string
- **TDbWell**(0x1c153fd0,≤3)：string + Point3d + f64×3 + bool + 硬指针
- **TDbVerticalSection**(0x1c1261e0,≤4)：Point3d + u16×3 + f64×4 + 硬指针×4 + string + TWellData 数组
- **TDbMTextNew**(0x1c0999c0)：bool + f64×2；**TDbPipeLabel**/PipeText/CircleText/WellDim/PipeMultDim/Stake 等标注类同构（Point2d/f64/string + 内嵌 TLabelStyle）
- 其余（TDbFlangeFitting/CableTrench/IDEntity/LowVoltSys/PipeCanal/SysSheet/WireDimNew/EquipDimNew/EquipmentDim 等）字段已逆，完整清单见证据 ledger。

> **版本门控双层**：外层 `>N → eInvalidVersion(0x12d)`；内层 `≤1`（或 ≤2/≤3）裸读 vs `>1` 加密读。字段偏移/类型两组一致，仅读写机制不同。字符串统一 `sub_1c024960`（readString→TWCString）。硬/软指针旧版 vtable 0x88/0x98（AcDbObjectId），新版 TDReadItem。

## 16. 各 CAD 版本（sys19~25）序列化格式一致性

7 个 sys 版本的 tch_kernal.arx 序列化格式**字段序列/类型/版本门控完全一致**，差异仅「成员偏移平移」和「filer 虚表偏移」：

| 版本 | 成员偏移 | filer 虚表(readString/readDouble/readByte) | 运行库 | 结论 |
|---|---|---|---|---|
| sys19x64 | **整体 +0x20** | 0xb8/0x180/0x150 | mfc100u (VS2010) | 偏移 +0x20 |
| sys22/24/25 | 同 sys24 | 0xc0/0x188/0x158 | mfc140u (VS2015) | 复用 sys24 |

- **sys19 偏移 +0x20 根因**：VS2010 构建下 `TDPtrList` 容器 72 字节（vs VS2015 64 字节），沿继承链累计后派生类字段后移 0x20。非字段增删。
- **filer 虚表差异**（sys19 0xb8/0x180/0x150 vs 其余 0xc0/0x188/0x158）是 ObjectARX 2019→2024 SDK 插了一个虚函数导致 +0x08，属 ABI 差异，**不影响文件格式**。
- **CADCraft 建议**：纯文件解析时四个版本解析逻辑完全共用（按字段顺序/类型提取），偏移仅是逆向标注层面差异。若需按对象内存 offset 读写，sys19 把 sys24 字典所有 offset 统一 +0x20 即可。
