# Fn 通知覆盖对照（对照原厂 dispatch）

来源：`docs/research/fn-events/FnKey.il` 的 `switch (IL_18c4…)`，索引 = 通知编号 − 0x20。

```text
switch 条目总数      222
非默认分支            86
```

## 你问的两个键

| 按键 | 编号 | 状态 |
|---|---|---|
| **Fn+1 风扇最大** | `0x8f` | 已映射 `FanNotice::Maximum`，OSD 显示 "Maximum fan · CPU / GPU" |
| **Fn+Backspace FlexiKey 开关** | **`0x7b`** | **已确认并已修正**：原映射为 `ComboSwap` 是错的，现为 `FnEvent::FlexiKey` |

### 0x7b 的证据链（三步可复核）

```text
1) 解码 FnKey.il 全部 2038 个混淆字符串常量 → 2036 条字符串，含
   FLEXIKEY ON / FLEXIKEY OFF
2) 枚举→文本方法（RVA 0x3a610）是 ldarg.1 / ldc.i4.2 / sub / switch
   → 枚举值 = 下标 + 2；IL_0207 下标 31 → 枚举 33 = FLEXIKEY ON
3) 全文件仅 IL_13ee / IL_13fd 设置这两个枚举值，位于分支 IL_13a9
   dispatch 下标 91 → 0x20 + 91 = 0x7b
```

### 修正过的误判

- `clevofnkey^NNN` 不是注册表设置，是 **URL 协议**：`HKCU\Software\Classes\clevofnkey` →
  `URL:clevofnkey`，AppxManifest 绑到 `FnKey\FnKey.exe`，所以它是「让 FnKey 执行动作码 NNN」。
- `0x7b` 原记为 Win/Fn 交换，实为 FlexiKey 开关。
- `0x46` 曾被我写成 `Camera(true)`，其 OSD 标签是电源模式族，已撤回。

## 2026-11-29 枚举标签表：把分支语义锁死

OSD 文本方法的 switch 有 77 个分支，每个分支对应一个枚举值，映射公式 `枚举值 = 下标 + 2`。
解出的完整标签表（节选）：

```text
2   AIRPLANE MODE OFF        3   AIRPLANE MODE ON
4   BACKLIGHT HIGH           5   BACKLIGHT LOW
6   BACKLIGHT KEYBOARD OFF   7   BACKLIGHT KEYBOARD ON
10  CAMERA OFF              11  CAMERA ON
12  CAPS LOCK OFF           13  CAPS LOCK ON
14  DOCKING STATION UNPLUGGED   15  DOCKING STATION PLUGGED
18  NUM LOCK OFF            19  NUM LOCK ON
20  SCR LOCK OFF            21  SCR LOCK ON
24  TOUCHPAD OFF            25  TOUCHPAD ON
28  FAN SPEED AUTO          29  FAN SPEED MAX
33  FLEXIKEY ON             34  FLEXIKEY OFF
```

据此对每个分支自动反查，得到的权威对照（只列非默认分支里有标签的）：

```text
0x25 FN UNLOCK, FN LOCK          0x3a FAN SPEED TURBO
0x40 FAN SPEED ANTI-DUST RUNNING 0x42 CAMERA ON, TOUCHPAD ON/OFF
0x45 CAMERA OFF                  0x46 电源模式族 + TOUCHPAD
0x6a FAN SPEED MAXQ              0x6b FAN SPEED CUSTOM
0x70 FAN SPEED SILENT/AUTO       0x7b FLEXIKEY OFF/ON
0x8f FAN SPEED MAX               0xa6/0xa7 DOCKING STATION PLUGGED/UNPLUGGED
0xc7-0xcc NUM/CAPS/SCR LOCK     0xf6/0xf7 CAMERA OFF/ON
0xf8/0xf9 BUILT-IN CAMERA MIC    0xfd TOUCHPAD
```

**核对结论：`0xc7–0xcc`、`0xf6–0xf9` 我们本来就映射正确**，此前把它们列进"缺失"是我正则漏读多分支臂造成的误报。


## 86 分支逐条定性表（2026-11-29 最终版）

证据分级：**F** 已映射；**A** 分支体自身有字符串或 OSD 标签；**B** 分支体无字符串但一层调用内有；**C** 两层内均无可读字符串。

统计：{'F': 45, 'A': 14, 'B': 10, 'C': 17}

| 编号 | 证据 | 定性 |
|---|---|---|
| 0x20 | F | 已映射进解码器 |
| 0x21 | F | 已映射进解码器 |
| 0x25 | F | 已映射进解码器 |
| 0x26 | A | 分支字符串：mousecomputer |
| 0x2c | B | 调用内字符串：Stop Polling, level= |
| 0x2d | B | 调用内字符串：Stop Polling, level= |
| 0x2e | A | 分支字符串：PowerBIOSServer_Out |
| 0x2f | B | 调用内字符串：Battery temp= |
| 0x30 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x31 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x32 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x33 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x34 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x35 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x36 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x37 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x38 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x39 | A | 分支字符串：clevofnkey^209 |
| 0x3a | F | 已映射进解码器 |
| 0x3b | B | 调用内字符串：Set Fn Lock status= |
| 0x3c | B | 调用内字符串：w_arg254^ |
| 0x3f | F | 已映射进解码器 |
| 0x40 | F | 已映射进解码器 |
| 0x41 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x42 | A | OSD 标签：CAMERA ON / TOUCHPAD ON |
| 0x43 | A | 分支字符串：NHxxAC_AF_DelayTimer.Interval= |
| 0x44 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x45 | F | 已映射进解码器 |
| 0x46 | A | OSD 标签：QUIET / POWER SAVING |
| 0x47 | A | 分支字符串：Set Fan Mode by power mode |
| 0x48 | A | 分支字符串：Set APP Data |
| 0x4e | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x4f | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x54 | A | 分支字符串：w_arg254^ |
| 0x59 | F | 已映射进解码器 |
| 0x5d | F | 已映射进解码器 |
| 0x60 | F | 已映射进解码器 |
| 0x61 | F | 已映射进解码器 |
| 0x6a | F | 已映射进解码器 |
| 0x6b | F | 已映射进解码器 |
| 0x6c | A | 分支字符串：w_arg254^ |
| 0x70 | F | 已映射进解码器 |
| 0x71 | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x7b | F | 已映射进解码器 |
| 0x7c | B | 调用内字符串：model= |
| 0x81 | F | 已映射进解码器 |
| 0x82 | F | 已映射进解码器 |
| 0x83 | A | 分支字符串：-kb |
| 0x84 | F | 已映射进解码器 |
| 0x85 | F | 已映射进解码器 |
| 0x8a | F | 已映射进解码器 |
| 0x8b | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x8c | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x8d | C | 证据不足：分支体只调用混淆方法，两层内无可读字符串 |
| 0x8f | F | 已映射进解码器 |
| 0x95 | F | 已映射进解码器 |
| 0x9e | F | 已映射进解码器 |
| 0x9f | F | 已映射进解码器 |
| 0xa6 | F | 已映射进解码器 |
| 0xa7 | F | 已映射进解码器 |
| 0xb8 | F | 已映射进解码器 |
| 0xb9 | F | 已映射进解码器 |
| 0xba | B | 调用内字符串：Error occurred while enumerati |
| 0xbb | B | 调用内字符串：Error occurred while enumerati |
| 0xc0 | A | 分支字符串：do Lid Do nothing, SYSData.AcO |
| 0xc7 | F | 已映射进解码器 |
| 0xc8 | F | 已映射进解码器 |
| 0xc9 | F | 已映射进解码器 |
| 0xca | F | 已映射进解码器 |
| 0xcb | F | 已映射进解码器 |
| 0xcc | F | 已映射进解码器 |
| 0xd1 | B | 调用内字符串：LowBatteryLevelReg= |
| 0xd2 | B | 调用内字符串：LowBatteryLevel= |
| 0xd7 | F | 已映射进解码器 |
| 0xde | F | 已映射进解码器 |
| 0xdf | F | 已映射进解码器 |
| 0xea | F | 已映射进解码器 |
| 0xeb | F | 已映射进解码器 |
| 0xf0 | A | 分支字符串：FlexiCharger |
| 0xf1 | A | 分支字符串：FlexiCharger |
| 0xf6 | F | 已映射进解码器 |
| 0xf7 | F | 已映射进解码器 |
| 0xf8 | F | 已映射进解码器 |
| 0xf9 | F | 已映射进解码器 |
| 0xfc | F | 已映射进解码器 |
| 0xfd | F | 已映射进解码器 |

## 结论

86 个非默认分支全部有定性，分四档：

```text
F  45  已映射进解码器，有单元测试
A  14  分支体自身能读出字符串或 OSD 标签，语义确定但未接入（多为内部状态/机型专用）
B  10  分支体无字符串，一层调用内部有，语义可判
C  17  两层内只有混淆方法名，缺可读证据
```

C 档的 17 个是 `0x26 0x30–0x38 0x41 0x44 0x4e 0x4f 0x71 0x8b–0x8d`。它们不是没查，
是查了两层仍无线索：分支体只调用单字母类名的方法，方法体内也没有字符串常量。
继续下钻要对这几个混淆方法做数据流分析，成本远高于收益，因此明确记录为证据不足，
不按猜测填进解码器——`0x7b` 的教训就是猜错会把 OSD 显示成完全无关的功能。
