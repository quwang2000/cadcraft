# 天正 DWG 字段字典（逆向沉淀）

> 本文档把天正 ARX 自定义对象的 DWG 序列化逆向成果系统化，作为「查字典 + 对照 Frida」的基础，避免重复猜字段。
> 所有地址为 **sys25 tch_kernal.arx**（sha256 `21a35059…`，ImageBase `0x1c000000`）。sys24 逻辑一致、地址需另行换算。

## 1. 通用实体结构（所有天正实体共享）

```
object_type (10bit) → AcDbEntity common data (187bit) → proxy fields (73bit) → TEntityBase → 派生字段
```

- **common data**（`read_common_entity_data`，acadrust 已实现，187bit）：layer/color/ltscale/lineweight 全对。
- **proxy fields**（73bit）：`class_id`(BL=64) + `dxf_subclass`(空) + `dwg_version`(BL) + `maintenance_version`(BL) + `from_dxf`(bit)。
- **注意**：文字/散水等实体的 common data 里 visual 字段比墙多 8bit（edge handle，flag2=1 读空 hard-pointer），导致 class_id 读成 0、后续全错位。这是「精确读前导」的坑。

### TEntityBase::DwgInFields（`0x1c49a430`，357 指令）字段序列

| 顺序 | 字段 | 读法 | 条件 |
|---|---|---|---|
| 1 | version byte | `readByte`(vtable 0x158) | — |
| 2 | field_version byte | `readByte`(0x158) | v>8 |
| 3 | Layout2Wcs 字符串 | `readString`(vtable 0xc0) | v≥10 |
| 4 | fixed_double1 (+0x08) | `TDReadDouble`(version=field_version, flag=[this+0x108]) | v>1 |
| 5 | fixed_double2 (+0x10) | `TDReadDouble` | v>2 |
| 6 | 软指针列表 (+0x20/+0x60) | flag byte + count + N×`TDReadItem(SoftPointerId)` | v>3 |
| 7 | 字段容器 (+0xa0) | `DwgIn@TEntityFields`(0x1c4911d0) | v>4 |
| 8 | XDataMap (+0xd0) | 虚函数 | v>5 |
| 9 | GUID (+0x118) | `readString`(0xc0) | v>7 |
| 10 | flag byte (+0x120) | `TDReadItem(byte)` | v>9 |

### 关键函数地址（sys25）

| 符号 | 地址 |
|---|---|
| TEntityBase::DwgInFields | 0x1c49a430 |
| TDbCurveEntity::dwgInFields | 0x1c4a2020（→AcDbEntity + TEntityBase） |
| TDbText::dwgInFields | 0x1c3a5f10 |
| TDbMText::dwgInFields | 0x1c3a5e20 |
| TDbWall::dwgInFields | 0x1c1d8450 |
| TDbOpening::dwgInFields | 0x1c2e1130 |
| TDbPolyCurveEnt::dwgInFields | 0x1c50e650（散水/台阶/坡道的基类） |
| TDbSlab::dwgInFields | 0x1c3190d0（板） |
| TDbApron::dwgInFields | 0x1c21a250（散水，→TDbPolyCurveEnt） |
| TDbStep::dwgInFields | 0x1c3309f0（台阶） |
| TDbAscent::dwgInFields | 0x1c21dfd0（坡道） |
| TDbAxisLabelSet::dwgInFields | 0x1c2321c0（轴号组） |
| ReadPoly2D@TchExport2 | 0x1c4d3340（板/柱顶点的 readPoint2d+readDouble） |
| 密钥生成 sub_1c52b610 | 0x1c52b610 |

### TDRead\* 加密函数（version 门控）

| 函数 | 地址 | 签名/读法 |
|---|---|---|
| TDReadDouble | 0x1c4ab370 | (version, flag, filer, out double) |
| TDReadItem(byte) | 0x1c4ab930 | (version, flag, filer, out u8) |
| TDReadItem(ushort) | 0x1c4aba50 | (version, flag, filer, out u16) |
| TDReadItem(Point3d) | 0x1c4abda0 | (version, flag, filer, out Point3d) |
| TDReadItem(Point2d) | 0x1c4abd40 | (version, flag, filer, out Point2d) |
| TDReadItem(Vector3d) | 0x1c4abef0 | (version, flag, filer, out Vector3d) |
| TDReadItem(SoftPointerId) | 0x1c4abd30 | (version, flag, filer, out SoftPointer) |
| TDReadHardPointerId | 0x1c4ab4a0 | (version, flag, filer, out HardPointer) |
| TDReadInt32 | 0x1c4ab5d0 | (version, flag, filer, out i32) |
| TDReadBool | 0x1c4ab050 | (version, flag, filer, out bool) |

**version 门控**：version<16 走 filer 明文读（readDouble=raw double 64bit+字节对齐 / readInt16=raw short 16bit / readPoint3d=BD×3），version≥16 走 readString+解密。

## 2. 加密 / 密钥

### 密钥生成 sub_1c52b610（签名 `(out, version, flag)`，输出 16 字节）

输出结构体：`+0=uint16(k8&0xffff)` / `+4=version` / `+8=k8` / `+0xc=key2`；`key1=(k8&0xffff)>>8`。

| version | key2 | k8 |
|---|---|---|
| <17 | 0x41 固定 | 0x528 固定 |
| 17 或 ≥21（flag≤0x63） | 0xdf | flag+0x9d2 |
| 17 或 ≥21（flag>0x63） | 0xc6 | 0x9d2 |
| 18/19/20 | 各 5 段 flag 分段（key2 乘数 5→6→7→8→3，k8 乘数 10→11→13→15→8） | |

### 解密算法 sub_1c52c8f0（四步）

1. Base-26 解码：`c0=unit[2i]-key2, c1=unit[2i+1]-key2, byte=c0*26+c1`
2. XOR：`byte ^ key1`（key1=k8 高字节）
3. 字符串反转（version≥20）
4. `Delete(0,1)+Delete(1,1)`（去掉 2 个填充字符）

## 3. 各实体字段字典

### 3.1 墙 TCH_WALL / TDbWall

- **几何**：main 流 BD double 明文，流序 **(Y,Z,X)**，起点 bit509（扫描法定位）。起点 Point3d=+0x158(X/Y/Z)，终点=+0x170。
- **墙厚** = `tail[12]`（250/120mm，左右墙皮间距；COM 侧 LeftWidth+RightWidth=TotalWidth 印证）。
- **墙高** = `tail[5]`（3000mm）。
- **渲染**：中心线 ± 法向量×半厚 成双线，拐角处外角延长到交点（`expand_wall_double_lines`）。

### 3.2 门窗 TCH_OPENING / TDbOpening

- **位置** = `extract_position_v9`（中心点）。
- **宽** = `tail[1]`（1500mm）。**高** = `tail[3]`（1800mm，3D 高度）。
- **旋转角** = `tail[4]`（**弧度**，π=横向、π/2=竖向）。
- **类型** = `named_fields["门窗用途"]`（"普通窗"/"普通门"/"防火门"，含"门"=门）。
- **符号深度** = 宽 × **0.975**（插件 measure.py 实测 4 个 TDbOpening 包围盒深宽比）。
- **块造型**：窗=墙中线横线，门=门扇对角线（`extract_opening_segments_v8`）。

### 3.3 柱子 TCH_COLUMN

- **柱心** = `extract_position_v9`。
- **截面** = 500×500 正方形（raw double 对角线 2 点 @bit505/765，半宽 250）。

### 3.4 轴号组 TCH_AXIS_LABEL / TDbAxisLabelSet

- **轴号数 N** = `tail[2]`。
- **数字** = `named_fields`（"1"~"N" / "A"~"D"，跳过"变前项排列编号"）。
- **间距** = `tail[4], tail[6], ...`（**(X,Y) 对**，3900mm，累积）。
- **圆圈半径** = `tail[2N+4]` = 40mm。
- **字高** = `tail[2N+6]` = 4（图纸单位，×图元比例=mm）。

### 3.5 文字 TCH_TEXT / TDbText

- **内容** = `named_fields`（明文）。
- **位置点** = main 流 Point3d（+0x158），流序 (Y,Z,X)。
- **字高** = `tail[1]`（3.5，图纸单位）。**旋转** = `tail[2]`（度）。**对齐** = `tail[3]`。

### 3.6 尺寸标注 TCH_DIMENSION2 / TDbDimension2

- **位置点** = `extract_position_v9`。**方向角** = `tail[1]`（弧度）。**尺寸线距离** = `tail[2]`。**段值** = `tail[3..3+N]`（mm）。

### 3.7 楼面（散水/台阶/坡道/板）

- **散水 TCH_APRON**：插入基点=`extract_position_v9`(elevation **-450**)，顶点=main 流 BD 三元组（流序 Y,Z,X，Z=elevation=-450），散水宽度=`tail[10]`=600mm，渲染=轮廓线（内边缘 + 向外偏移 600 的外边缘）。
- **台阶 TCH_STEP**：顶点数 N=0（无顶点数组），参数化矩形——`tail[1]`=踏步数、`tail[4]`=踏步宽(300)、`tail[5]`=踏步高(150)、`tail[2]`=方向角。台阶深度=踏步数×踏步宽，宽度=门宽(默认 1000)。
- **坡道 TCH_ASCENT**：顶点数 N=0，参数化矩形——`tail[1]`=方向角(π/2竖/3π/2)、`tail[3]`=门宽(2100)、`tail[4]`=坡道长度、`tail[5]`=超出宽(450)、`tail[6]`=300。坡道矩形=坡道长度×(门宽+超出宽)。
- **台阶/坡道几何公式**（用户提示）：门宽 + 超出宽 + 坡道长度 + 平台宽 + 台阶基数 → 位置 `extract_position_v9` + 方向旋转的矩形。
- **基类 TDbPolyCurveEnt::dwgInFields 字段序列**：readByte version → 软指针(+0x148，引用建筑轮廓) → 顶点数 N(readInt16/TDReadItem ushort，散水=4/台阶坡道=0) → N×(readPoint3d/TDReadItem(Point3d) + readDouble elevation)。

## 4. 位流编码速查

| 类型 | 编码 | 备注 |
|---|---|---|
| BD double | 变长（~66bit） | readPoint3d/readPoint2d/墙几何 |
| raw double (RD) | 64bit + 字节对齐 | readDouble(0x188) |
| raw short (RS) | 16bit | readInt16(0x148) |
| BS (bit short) | 2bit 前缀 | 字符串 char_count |
| BL (bit long) | 2bit 前缀 | class_id 等 |
| handle | form byte + counter 字节 | 软指针/硬指针 |

## 5. 关键教训

- 记忆里的旧地址全错（0x1c3a7578=subTransformBy、0x49c420=GetGrip），用 `native_functions_search` 符号枚举拿正确地址。
- extract_position_v9 读文字位置点碰巧对（raw_data bit183 扫到 BD 三元组），但这是暴力扫描非精确读。
- 文字和墙在不同图框（文字 X 负区=面积标注，墙 X 正区=建筑平面），「坐标系不一致」是误判。
- 楼面/柱顶点用 raw double 或 BD 因实体而异（柱=raw double、散水=BD 三元组流序 Y,Z,X），不能想当然。
