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

## 未解码的 47 个分支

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

## 结论

**没有全反编译完**：86 个有效分支里还有 47 个没定性。之前的"宽标识符 34/35"指的是我们自己的解码表覆盖，不等于原厂分支全覆盖。要继续做的是逐分支定性这 47 个。
