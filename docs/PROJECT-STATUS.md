# HIMARI 项目现状（2026-11-28 17:58）

本文是可交付的项目状态快照：什么能用、什么不能用、哪些结论有实测支撑、哪些还没有。
所有数字都来自本仓库当前代码和本文标注的日志/脚本，未标注的部分一律视为未验证。

---

## 1. 这是什么

Slint + Rust 的四代 Clevo 控制中心替代品（CC4.0 对齐），Windows 常驻 + 托盘 + 独立 OSD 层，
通过签名的 AcpiBridge / DCHU IOCTL 与 EC 通信。

```text
crates/protocol   设备协议：帧编解码、后端选择、Fn 事件解码
crates/app        常驻进程、UI、托盘、OSD、Fn 动作、各项系统控制
crates/uninstaller 卸载器
vendor/           打过补丁的 Slint Skia 渲染器
scripts/          构建、部署、验收、性能与诊断脚本（PowerShell + bash）
docs/             设计、协议、验收记录（verification.md 为追加式实测日志）
```

规模：`crates/app/src` 55 个模块，`crates/protocol/src/lib.rs` 已从 1774 行拆到 398 行
（`model` / `frames` / `dchu` / `error` / `windows_backend`）。仓库历史 144 个提交。

---

## 2. 当前可复现的验证结果

```text
cargo test --workspace        157 项通过（app 114 / uninstaller 4 / protocol 39）
Windows Release 构建          通过（scripts/build-windows.sh，产物 2026-11-28 17:58）
check-unsafe.sh              unsafe 111 / 上限 111，101 个块，0 处缺 SAFETY
```

性能（`scripts/perf-report.ps1`，未设 `HIMARI_PREWARM`，三轮中位数，测量窗口全程在屏外）：

```text
global max_ms   median 14.24   gaps_over_33ms 0
page 2 Cooling  13.54 ms       （此前 18.60）
其余 10 页      9.57 – 13.74 ms
11 页全部 <= 16.67 ms
```

---

## 3. 功能覆盖：说什么能用，说什么只是"对齐了协议"

### 3.1 已实现并有读写路径

电源档位（Performance / Entertainment 等）、风扇自动/最大/Turbo/静音/MaxQ/自定义十点曲线、
防尘、键盘 RGB（15 色、静态/呼吸/循环、亮度、睡眠计时、开机效果）、FlexiKey 绑定引擎、
FlexiCharger 阈值、触控板/摄像头/飞行模式、GPU 切换与 NVIDIA 断电、屏幕亮度与伽马、
音频、任务栏与外观、显示器超时与屏保、Fn 组合键解析与 OSD、托盘常驻、开机服务、卸载器。

### 3.2 硬件能力位报告"不支持"（本机边界，不是未实现）

```text
CPU OC / Simple GPU OC / IQST / PD power level / 灯条与上盖 logo   BIOS 能力位为 0
OLED care                                                         面板标志为 0
```

### 3.3 Fn 通知解码覆盖

原厂 FnKey dispatch 有 222 个 switch 条目、86 个非默认分支。逐分支定性（证据分级见
`docs/fn-coverage.md`）：

```text
F  49  已映射进解码器，每条有解码测试
N  20  内部通知（日志、注册表阈值、旧控制台转调、NVIDIA 供电枚举、合盖配置等），
       明确不接，逐条写明原因
C  17  两层调用内（部分已下钻到三层）没有可读字符串，证据不足，不猜
```

关键修正：`0x7b` 原被映射为 `ComboSwap`（Win/Fn 交换），经字符串表 + 枚举表 +
dispatch 下标三步证据链证明是 **FlexiKey 开关**，已改。`0x46` 曾误标为摄像头，已撤回。

`clevofnkey^NNN` 不是注册表设置，是 **URL 协议**（`URL:clevofnkey` → `FnKey\FnKey.exe`），
即"让 FnKey 执行动作码 NNN"。

### 3.4 未在真机验证

```text
F2 显示切换（Internal/Clone/Extend/External，走 CCD API）   只有编译与单元测试
0x84 打开 Windows 恢复设置                                  只有编译与单元测试
0x7b FlexiKey 的 OSD 文案                                    没按过
物理 Fn 组合键全套、冷启动行为、重启后 MUX 切换               一直没做
```

---

## 4. 本次会话发现的缺陷与处置

| 缺陷 | 证据 | 处置 | 状态 |
|---|---|---|---|
| 开机/唤醒无条件重写电源与风扇档位，写入的正是原厂 CC 拥有的同一个字节 | `boot_agent.rs` 两条路径 | 默认不再写，只记日志；`HIMARI_APPLY_POWER=1` 才执行 | 已改（658b4b9） |
| 键盘过滤守卫每 5 秒（开机 180 秒内）/每 60 秒对共享设备盲写 | `input_recovery.rs` | 改为取得所有权时写一次、原厂 CC 退出后再写一次，其余时间只扫进程 | 已改（76e6736） |
| 温度读数不合理：10% 负载下 `cpu_temp_c = 95–97` | `boot-agent.log` 60 秒采样 | 未修，仅记录。程序不使用该值做任何决策 | **未修** |
| 档位字节语义未证实：读回是 2，我们按枚举认为 2 = Performance，但没有对照原厂界面确认 | 无原厂 UI 对照证据 | 未定论。这是当前"掉频"怀疑链的核心未知项 | **未定论** |

### 掉频调查的当前状态

用户实验：退出 HIMARI 后掉频明显减少——这是目前最强的指向性证据，程序确实参与其中。

已排除（查过代码）：没有 `timeBeginPeriod` / `NtSetTimerResolution`、没有
`SetThreadExecutionState` / `PowerCreateRequest`、没有忙等待；UI 空闲时不渲染
（`idle_submissions=0`）。

已提供隔离开关：

```text
HIMARI_NO_POLL=1        进程/托盘/界面存活，但不碰 EC、不碰驱动、不采任何遥测
周期                    1 秒 → 2 秒；EC 全读 5 秒 → 10 秒
--keyboard-filter-probe disable   可单独停用键盘过滤驱动做对照
```

**机制尚未确认。** 下一步只能靠对照实验（见第 6 节），不能靠猜。

---

## 5. 部署现状

```text
安装路径   C:\ProgramData\Himari\himari.exe（服务 HimariBoot + HKCU Run 同一路径）
已安装版本 3E557B752D3FC29896D9BC8F75E50B578C69AAEB20FFB9F0AF2B34E3C4E369D2（2026-11-28 15:12）
源码现状   领先已安装版本 7 个提交（含第 4 节的电源与键盘守卫改动），构建产物为 17:58
```

也就是说：**本仓库最新代码尚未部署到机器上。** 部署需要走卸载器 + `scripts/deploy.ps1`，
会重启后台进程。

---

## 6. 未完成清单（按我建议的优先级）

1. **确认掉频根因**：先用 `HIMARI_NO_POLL=1` 跑一段，再用
   `--keyboard-filter-probe disable` 跑一段，与正常模式三方对照。三者结果能定位到
   轮询、驱动常驻、还是根本无关。
2. **证实或推翻档位字节语义**：把原厂 CC 界面显示的档位与 `ReadAppSettings(1,1)` 的
   读回值对齐，确认 2 到底是不是 Performance。这条不证实，电源相关的一切都只能是"看起来对"。
3. **修温度读数**：`cpu_temp_c` 目前不可信，需要核对传感器来源与换算。
4. **部署 17:58 的构建**并复测。
5. 真机验收 F2 / 0x84 / 0x7b 三处新增行为。
6. 剩余 17 个 C 档分支若要继续，需要对混淆方法做数据流分析，成本高于收益。

---

## 7. 证据在哪儿

```text
docs/verification.md              追加式实测记录（所有实验、失败与回滚都在这里）
docs/fn-coverage.md               86 个 Fn 分支的逐条定性与证据链
docs/cc40-feature-parity.md       与原厂 CC4.0 的功能对照与验收状态
docs/fn-event-protocol.md         Fn 事件协议笔记
docs/keyboard-diagnosis-tooling.md 键盘诊断工具与方法
docs/research/fn-events/          反编译产物（FnKey.il 等）
scripts/perf-report.ps1           页面耗时三轮统计
scripts/check-unsafe.sh           unsafe 棘轮 + SAFETY 门禁
C:\ProgramData\Himari\*.log       运行日志（boot-agent / input-guard / fn-owner 等）
```

---

## 8. 一句话总结

协议层与界面层已经能跑、能测、能验收；**没有解决的是"我们写的字节是否等于原厂语义"这件事**，
它同时影响电源档位、温度读数和掉频。在这一点被证实之前，任何"已修好"的说法都不成立。
