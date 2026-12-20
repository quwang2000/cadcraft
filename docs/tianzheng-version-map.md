# 天正 T30 加密版本映射（V3–V9 全版本密钥表）

> 目标：让 CADCraft「高版本兼容低版本」，按实体 version 字节 + flag 字节精确生成解密密钥，
> 替代 `decrypt_field_dynamic` 的暴力枚举。

## 0. 核心结论

加密字段的密钥由 **两个输入** 决定：

| 输入 | 来源 | 含义 |
|------|------|------|
| `version` | TEntityBase::DwgInFields 读的**版本 byte**（filer 0x158） | 决定走明文/加密 + 分段公式 |
| `flag` | `*(byte*)(this+0x120)`（完整对象 +0x138） | 实体因字段类型而异，动态 37~43 常见 |

密钥生成函数：**`sub_1c52b610(out, version, flag)`**（sys25 `tch_kernal.arx`，sha256 `21a35059…`；
sys24 同逻辑，函数地址 +0x1760 偏移）。

输出结构体 16 字节：

```
+0x0  uint16  k8 & 0xffff
+0x4  uint32  version
+0x8  uint32  k8       (完整密钥)
+0xc  uint32  key2     (Base-26 密文落点)
```

解密三步用到：`key2`（Base-26 每码元减数）、`key1 = (k8 & 0xffff) >> 8`（XOR 字节）。

**版本门控**：`version < 17` 走明文路径（readDouble BD，不加密，密钥无实际作用）；`version ≥ 17`
走 text 流加密（readString 读密文 → 解密 → stod）。密钥分段按 version 分 5 路（见下表）。

## 1. 密钥公式全表

> 记 `f = flag`。`k8` 用于 `key1=(k8&0xffff)>>8`，`key2` 是 Base-26 落点。
> 前 3 段（version=20, flag<55）已 Frida 实测坐实：`flag=43 → key2=0x199, key1=3`。

### version < 17（含 version=16 及以下，明文路径）

| flag | k8 | key2 |
|------|-----|------|
| 任意 | `0x528`（固定） | `0x41`（固定） |

> 即「密钥 0x05」旧结论的来源：`key1 = 0x528>>8 = 0x05`。它只是 version<17 分支的特例。

### 默认分支（version == 17 或 version ≥ 21）

| flag | k8 | key2 |
|------|-----|------|
| `flag ≤ 0x63` | `flag + 0x9d2` | `0xdf` |
| `flag > 0x63` | `0x9d2`（固定） | `0xc6` |

### version == 18（0x12）

| flag 范围 | k8 | key2 |
|-----------|-----|------|
| `0–4`   | `f*10 + 0x72`  | `f*8 + 0x76` |
| `5–9`   | `f*11 + 0x93`  | `f*8 + 0xda` |
| `10–14` | `f*13 + 0x13a` | `f*8 + 0x13e` |
| `15–19` | `f*15 + 0x9d`  | `f*8 + 0x1a2` |
| `≥20`   | `f*18 + 0xd6`  | `f*3 + 0x206` |

### version == 19（0x13）

| flag 范围 | k8 | key2 |
|-----------|-----|------|
| `0–19`   | `f*10 + 0x68`  | `f*5 + 0xda` |
| `20–39`  | `f*11 + 0x89`  | `f*6 + 0x26a` |
| `40–54`  | `f*13 + 0x144` | `f*7 + 0x76` |
| `55–89`  | `f*15 + 0x9d`  | `f*8 + 0xda` |
| `≥90`    | `f*8 + 0xdf`   | `f*3 + 0x13e` |

### version == 20（0x14，当前 V9 主流）

| flag 范围 | k8 | key2 |
|-----------|-----|------|
| `0–19`   | `f*10 + 0x72`  | `f*5 + 0xd0` |
| `20–39`  | `f*11 + 0x25`  | `f*6 + 0xda` |
| `40–54`  | `f*13 + 0xe0`  | `f*7 + 0x6c` |
| `55–89`  | `f*15 + 0x101` | `f*8 + 0x13e` |
| `≥90`    | `f*8 + 0x7b`   | `f*3 + 0x76` |

## 2. 分段规律（跨版本通用）

`key2` 的乘数随 flag 增长呈 `5 → 6 → 7 → 8 → 3`，`k8` 乘数呈 `10 → 11 → 13 → 15 → 8`。
只有**常量偏移**因 version 而异。这意味着一个 `match (version)` + 内部 `match (flag)` 即可实现全部密钥。

## 3. 解密链（与密钥表配套）

解密入口 `sub_1c4ae220(version, flag, 密文, 输出)` 四步（已实现于 `tianzheng.rs`）：

1. **Base-26 解码**：`c0 = unit[2i] - key2`，`c1 = unit[2i+1] - key2`，`byte = c0*26 + c1`
2. **XOR**：`byte ^ key1`（`key1 = (k8>>8)&0xff`）
3. **字符串反转**（version ≥ 20 时）
4. **Delete(0,1) + Delete(1,1)**（去掉加密时 Insert 的两个填充字符）

## 4. 现有实现 vs 本表

- `decrypt_field`（key2=0x18B, key1=0x05）：硬编码，仅对特定 flag 正确，是早期拟合。
- `decrypt_field_v8`（key2=0x199, key1=0x03）：硬编码，仅 version=20 flag=43 正确。
- `decrypt_field_dynamic`：枚举 flag=0..54 取「解密结果全 ASCII」的第一个——**正确但低效**，
  且覆盖不到 flag≥55。**本表可将其替换为 `gen_key(version, flag)` 直接计算。**

## 5. 待办（版本体系剩余）

- [ ] V8（version=2 明文）墙/文字几何序列化：大通湖建筑物.dwg，main 流 TWallData 起点/终点/高度，
      text 流开头 code unit `0x1546/0x1100` 是第四种编码待逆。
- [ ] 落地 `gen_key(version, flag)` 到 `tianzheng.rs`，替换 `decrypt_field_dynamic` 枚举。
- [ ] sys24/sys25 函数地址映射（+0x1760）正式记录，便于后续 Frida 定位。

## 附：证据

- `sub_1c52b610` 反汇编（sys25 sha256 `21a35059…`）：35 块 / 180 指令 / 自包含 / 2 调用者。
- sys24 sha256 `9b45ddea…` 同地址是 `TWCStringList` 析构器 → 证实两 arx 逻辑一致、地址偏移。
