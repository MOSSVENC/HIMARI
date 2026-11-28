# Fn 通知覆盖对照（对照原厂 dispatch）

来源：`docs/research/fn-events/FnKey.il` 的 `switch (IL_18c4…)`，索引 = 通知编号 − 0x20。

```text
switch 条目总数      222
非默认分支            86
我们已解码            39
未解码                47
```

## 你问的两个键

| 按键 | 编号 | 状态 |
|---|---|---|
| Fn+1 风扇最大 | `0x8f` → `IL_22b8` | **已解码**：`FanNotice::Maximum`，OSD 显示 "Maximum fan" 并带 CPU/GPU 转速。原厂该分支还有关联写操作，我们按"提示不当作写命令"处理，实际动作由 EC 完成 |
| Fn+Backspace FlexiKey 开关 | 未确认 | 候选 `0x83`（`Launch fnkey -kb` + `clevofnkey^20c`）与 `0x26`，尚未从分支体确认，不做猜测 |

## 逐分支定性表（2026-11-29 第二轮）

证据分级：**A** = 分支体内直接解出字符串；**B** = 分支体调用形态可判但无字符串；**C** = 目前证据不足。

| 编号 | 级别 | 定性 |
|---|---|---|
| 0x20 0x21 0x81 0x82 0x8a 0x9e 0x9f | A | `clevofnkey^201` → 键盘背光族 |
| 0x25 0x3a | A | `Disable Fn Lock` / `Enable Fn Lock` |
| **0x60 / 0x61** | A | **`GPU Turbo off` / `GPU Turbo on`**（已映射 `GpuTurbo(bool)`） |
| **0xb8 / 0xb9** | A | **`hall sensor on` / `hall sensor off`**（已映射 `HallSensor(bool)`） |
| 0x83 | A | `-kb` + `Launch fnkey -kb` → 打开键盘/FlexiKey 页面 |
| 0x84 | A | `control.exe /name Microsoft.Recovery` → 打开恢复设置 |
| 0x3f | A | `KB Status=` + `clevofnkey^20A` → 背光切换 |
| 0x95 | A | `UWPAppsflags=` + `OpenControlCenterUI=` → 控制中心开关 |
| 0xd7 0x8f 0xba 0xbb 0x3b 0x3c 0x2f | A | `SDCA029` / `SDC4143` / `clevofnkey^1ff` → GPU 切换与显卡族 |
| 0xc0 | A | `LIDACTIONAC` / `LIDACTIONDC` → 合盖行为 |
| 0xf0 / 0xf1 | A | `_StartCharger` / `_StopCharger` → 电池充电控制 |
| 0xc8–0xcc 0xd1 0xd2 0xde 0xdf 0xea 0xeb | A | `FlexiCharger` / `_BatteryManagerPlus_MCJ` → 充电阈值族 |
| 0x47 | A | `Set Fan Mode by power mode` / `SetFanMode: 6(Custom)` |
| 0x48 | A | `Set APP Data` |
| 0x45 | A | `Support limit NV GPU clock` |
| 0x46 | A | `Received Screen Off event and Shutdown`（MEDION 机型） |
| 0x42 | A | `CCD status Unknown` / `dchu` |
| 0x43 | A | `NHxxAC_AF_DelayTimer` 10 ms / 5 s |
| 0xfc | A | `Get Reg APP Data` |
| 0xfd | A | `clevofnkey^20d` + `\TPStatus.exe` → 触摸板 |
| 0x5d | A | `\TPStatus.exe` → 触摸板状态 |
| 0x54 0x6c 0xf6 0xf7 | A | 转调 `\cc30wk.exe 0x0025 / 0x0044 / 0x0034` |
| 0x39 0x4e 0x4f | A | `clevofnkey^209` |
| 0x26 | C | 只有 `mousecomputer`（机型名），无其它证据 |
| 0x2c 0x2d | B | 形态为「置值 → Sleep → 复位」的脉冲 |
| 0x2e | A | `PowerBIOSServer_Out` / `OutLog` |
| 0x30–0x38 | B | 连续 9 个分支，形态一致，疑为 Fn+F1..F9 的 OSD 资源 | 
| 0x40 0x41 0x44 0x7c 0x85 0x8b–0x8d 0xa6 0xa7 0xc7 0xf8 0xf9 | C | 分支体只调用混淆方法，无字符串，需继续下钻 |

## 仍未解码的分支

```text
0x26 0x2c 0x2d 0x2e 0x2f 0x30 0x31 0x32 0x33 0x34 0x35 0x36 0x37 0x38 0x39
0x3b 0x3c 0x41 0x42 0x43 0x44 0x45 0x46 0x47 0x48 0x4e 0x4f 0x54 0x60 0x61
0x6c 0x71 0x7c 0x83 0x84 0x8b 0x8c 0x8d 0xb8 0xb9 0xba 0xbb 0xc0 0xd1 0xd2
0xf0 0xf1
```

其中已能定位的：
- `0x60` / `0x61`：`GPU Turbo off` / `GPU Turbo on`（字符串直读）
- `0xf0` / `0xf1`：`_BatteryManagerPlus_MCJ` + `_StartCharger` / `_StopCharger`
- `0x84`：`control.exe /name Microsoft.Recovery`（打开恢复设置）
- `0x54` / `0x6c` / `0xf6` / `0xf7`：`\cc30wk.exe 0x0025 2`、`0x0044`、`0x0034`（转调旧控制台）
- `0xc0`：Lid 行为（AC/DC 各自的 Do nothing / Modern Standby）
- `0x2c` / `0x2d` / `0x39` / `0x83`：分支体调用含 `Sleep` 字样的方法，需进一步区分

## 2026-11-29 新证据：`clevofnkey^NNN` 是 URL 协议动作码

原以为这些是注册表设置值，实测不是：

```text
HKCU\Software\Classes\clevofnkey            → URL:clevofnkey
AppxManifest.xml  <uap:Protocol Name="clevofnkey">
   Application Executable="FnKey\FnKey.exe" EntryPoint="Windows.FullTrustApplication"
```

所以分支里的 `clevofnkey^201 / 209 / 20A / 20c / 20d` 是**通过 URL 协议让 FnKey.exe 执行动作码 NNN**，
不是写设置。据此：

| 分支 | 动作码 | 推测 |
|---|---|---|
| 0x20 / 0x21 / 0x81 / 0x82 / 0x8a / 0x9e / 0x9f | 201 | 键盘背光相关（与我们已实现的 Backlight 一致） |
| 0x39 | 209 | 待定 |
| 0x3f | 20A | 背光切换（已实现） |
| **0x83** | **20c** + 另起 `fnkey -kb` | **FlexiKey 相关的最强候选**：既启动 `fnkey -kb` 又激活 20c |
| 0xfd | 20d | 触摸板（已按 Toggle 处理） |

动作码表本身在 FnKey.exe 内部，是下一步要定位的目标。这条修正了此前"clevofnkey 是设置值"的误判。

## 2026-11-29 Fn+Backspace = 0x7b（已确认）

完整证据链，三步都能复核：

```text
1) 把 FnKey.il 里全部 2038 个混淆字符串常量解码，得到 2036 条字符串，其中有
   -770452983 => FLEXIKEY ON
   -770452969 => FLEXIKEY OFF

2) 定义这两个字符串的枚举→文本方法（RVA 0x3a610）开头是
     ldarg.1 / ldc.i4.2 / sub / switch (...)
   所以 枚举值 = switch 下标 + 2。IL_0207 在下标 31 → 枚举 33 = FLEXIKEY ON
   IL_0212 在下标 32 → 枚举 34 = FLEXIKEY OFF

3) 全文件只有 IL_13ee / IL_13fd 两处设置这两个枚举值，位于分支 IL_13a9 内。
   dispatch 里 IL_13a9 对应的下标是 91 → 通知编号 0x20 + 91 = 0x7b
```

该分支的行为：先检查两个能力位，再把 FlexiKey 状态读出来，为 1 显示
FLEXIKEY OFF、否则显示 FLEXIKEY ON，然后启动 500 ms 定时器关闭 OSD。开关本身由固件完成。

**我们此前把 0x7b 映射成 `ComboSwap(true)`（Win/Fn 交换）是错的**，已改为
`FnEvent::FlexiKey`，OSD 显示 "FlexiKey / Fn + Backspace"。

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

## 精确覆盖（修正）

```text
原厂非默认分支   86
我们已映射       43   （此前误报为 39）
真正缺失         43
```

## 结论

**没有全反编译完**：86 个有效分支里还有 47 个没定性。之前的"宽标识符 34/35"指的是我们自己的解码表覆盖，不等于原厂分支全覆盖。要继续做的是逐分支定性这 47 个。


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
