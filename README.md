# ACCELWORLD Clock —— 天宫时计

[![Version](https://img.shields.io/badge/Version-0.6.7.11-blue.svg)](rs/config/static/base.json)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](rs/rust-toolchain.toml)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

---

## 项目简介

基于时间膨胀倍率的自定义小时制时钟应用。根据设定的加速倍率（1x - 365x），实时显示加速后的时间，同时保留标准时间对照。灵感来自《加速世界》，界面以中文为主，提供农历、生肖、节气等中华传统文化元素。

> 当前技术栈：**Rust**（egui + eframe/glow 实心桌面 UI）。0.6.0.0 为原 Python（PyQt6 + Fluent Widgets）版本的定版，本仓库已在同版本号段内完成引擎重构（PL011–PL015）与 UI 推倒重塑（UIR，玻璃管线整体废弃），Python 版归档于 `.archived/`（git 忽略，仅供 golden 夹具再生）。
> 任务清单见 `x.progress.md`，已知问题见 `y.problems.md`，版本路线见 `m.milestone.md`，方案与审计见 `z.plan.md`。

## 目录

- [特性](#特性)
- [快速开始](#快速开始)
- [使用说明](#使用说明)
- [项目结构](#项目结构)
- [依赖](#依赖)
- [贡献指南](#贡献指南)
- [常见问题](#常见问题)
- [许可证](#许可证)

## 特性

- **时间膨胀计算**：根据可配置的加速倍率（1x - 365x）计算自定义时间流速，最大档现实 1 天 = 加速 1 年
- **实时时钟**：加速时间大字英雄区（等宽数字位不抖动）+ 标准时间对照 + 盘下读数带
- **实心桌面 UI**：「子夜星图」深色主题（黛蓝星图底 + 雄黄金单强调）+ 悬浮仪器坞（图标 + 标签）+ Tabler 图标字体子集 + MiSans Regular/Medium/Semibold 字重层级 + Barlow Medium 数字族（OFL，内嵌）+ 三级动效（可一键减少）
- **星盘主仪**：单环 12 小时四针表盘常驻——时/分/秒走现实（米白/星紫/朱红），第四根黄针走加速时刻（12h 取模，高倍率下肉眼可见地甩开时针）；盘左右 AM/PM 胶囊跟随现实半日亮起（文字变金色）；金圈按加速日进度从 2px 长到 10px、颜色走色谱并带灯带光晕；页头左为中文日期（hover 显示周数/节日/节气）、右为农历/月相/财神（hover 显示全部宜忌）；盘下读数「第 001 天 + 当天时间」与「现实」并排；倒计时/世界/闹钟为右侧抽屉页（PageHeader + 内容 + 固定 Footer）；天气/设置同为抽屉页但整页不滚动，正文超出抽屉内容区即裁掉；开启时主仪缩让不退场
- **农历信息**：天干地支年、生肖、月相、节气、公历节日、拜财神方向（时辰数据已就绪，页头展示待接入）
- **世界时钟**：固定 hero（城市名 + 大号 24h 时间 + 日期周几 + `+8 时区`）+ 下方可滚动城市列表；城市行常显 pin（删除左侧），hover 只变色，点击固定为 hero；底部搜索支持中文 / 英文 / 拼音，291 城 SQLite 主表命中（12 中国 + 279 境外），国内表外城市走 geocoding 并落 SQLite 缓存
- **倒计时功能**：多目标列表（hero 与近期节日固定在上方，只有目标卡列表滚动；卡片右缘 +8px 的 4px 金色浮钮（右边距 8/4/8 居中）+ 上下 16px 渐隐 + 滚动时呼吸的小三角，视口不足一张卡整块隐藏），法定/传统节日自动派生；目标时刻支持 `2027` / `2027-2` / `2027-2-6` / `3-3` / 完整时分，过去时间拒绝；回车与「添加」等价，失败在时刻标签行右端内联提示
- **天气显示**：天气城市跟随世界页 hero，无城市选择器/刷新按钮；打开程序强制刷新，运行期每 30 分钟自动刷新；Open-Meteo 免费 API，当前 / 24 小时折线（高度自适应，每小时圆点，每 3 小时标温度）/ 周范围条（3–7 日按高度跌落，每日天气图标，日期/温度定宽）；首块与指标三列内容居中；高度不足时先减周块天数，再压三处间隔，最后隐藏周块；整页不滚动，正文超出抽屉内容区即裁掉；天气页不显示错误行、只写日志并保留旧值；当前城市失败仍弹应用内 toast；冷启动先显示磁盘缓存，首帧后后台更新；设置 → 使用代理服务器可开关代理并填写代理服务器；有代理时直连与代理并发竞速，两通道都失败保留旧值并按 5s/15s/30s/1m/2m 快速重试，仍失败转 10 分钟长周期，断网重启不空白
- **设置**：主题只读、减少动效开关、代理开关 + 代理字段、关于三行；按块盒子化（行高取最高盒、盒中线对齐；组内 10px、组间 20px）；关于保留 20/600 标题 + 2px 横线；数据来源只显示 `Open-Meteo`，字体值用半角 `(OFL)`；尾签右对齐、距抽屉内容底 20px；整页不滚动，高度不足按关于标题→字体→数据来源→尾签间隔 20→10 逐档跌落；删关于后横线顶部按物理相位修正
- **闹钟功能**：多闹钟、默认铃声、快捷启动一次性快速倒计时、单次/星期重复、系统通知提醒、启动与睡眠补提醒、删除两步确认；快速倒计时不新增闹钟、不持久化
- **系统集成**：系统托盘菜单树（显示/隐藏/退出，关闭按钮隐藏驻留；托盘不可用时关闭直接保存退出）+ 全局热键（Ctrl+S 保存 / Ctrl+Q 退出）
- **配置持久化**：倍率、城市、世界时钟 hero、倒计时目标、闹钟、窗口几何等自动保存；窗口启动按当前显示器工作区夹取（尺寸/位置不在屏外）；世界城市 geocoding 缓存落 exe 同目录 `world_cache.sqlite`

## 快速开始

### 环境要求

- Rust stable 工具链（见 `rs/rust-toolchain.toml`）
- Windows：MSVC 链接器（VS Build Tools，含 C++ 工作负载）

### 构建与运行

```powershell
cd rs

# 开发运行（真窗）
cargo run -p accel-app

# 发布构建
cargo build --release        # 产物 rs/target/release/accel-app.exe
```

### 验证

```powershell
# 四关卡 CI：格式 / clippy / 全量测试 / core 依赖树零 GUI
pwsh rs/ci.ps1

# 仅测试
cargo test --workspace

# UI 截图探针（真窗逐页 PNG 后自动退出，输出到指定目录；固定测试几何）
$env:ACCELWORLD_UI_SHOT=".temp/ui_shots"; $env:ACCELWORLD_UI_SHOT_GEOMETRY="900x500"; cargo run -p accel-app

# 布局盒 / 文字 alpha / 字体下探矩阵探针（正常模式零影响）
$env:ACCELWORLD_LAYOUT_PROBE="1"; cargo run -p accel-app
$env:ACCELWORLD_TEXT_PROBE="1"; $env:ACCELWORLD_TEXT_MATRIX="1"; cargo run -p accel-app
```

## 使用说明

### 界面操作

- **导航**：底部悬浮仪器坞（图标 + 标签）切换——时钟图标回主仪 home，倒计时 / 世界时钟 / 天气 / 闹钟以右侧抽屉页展开（主仪缩让仍走时）；抽屉页头可关闭（ESC 同效），右端齿轮打开设置抽屉（主题 / 减少动效 / 使用代理服务器 / 关于）
- **调节倍率**：时钟页 360px 短条（1×/365× 端标，拖动即生效，松手落盘），整数档，支持方向键逐档调节；拖到 365 档显示「现实 1 天 = 加速 1 年」
- **世界时钟**：hero 固定显示当前 pin 的城市；城市行常显 pin（删除左侧），hover 只变色，点击替换 hero；hero 不能直接删除，先 pin 新城市；底部搜索框支持中文 / 英文 / 拼音，多结果先选后加
- **倒计时**：hero 与近期节日固定，目标卡列表独立滚动（卡片右缘 +8px、右边距 8/4/8 居中的 4px 金色浮钮 + 上下渐隐 + 滚动时呼吸的小三角）；页脚固定表单新增目标（名称 + 目标时刻），Trash 两步移除；时刻支持短日期/完整时分，回车与添加等价；hero 默认下一个春节，可点近期节日切换；自定义目标全部在下方列表
- **天气**：自动跟随世界页 hero 城市（换 hero 即换天气）；打开程序刷新，运行中每 30 分钟自动刷新；失败按 5s/15s/30s/1m/2m 快速重试，仍失败转 10 分钟长周期；天气页不显示错误行、只写日志并保留旧值；当前城市失败仍弹应用内 toast；24 小时折线每小时圆点、每 3 小时标温度；周范围条随高度从七日减到三日，再压间隔，最后隐藏；整页不滚动，内容超出抽屉底即裁掉；值在卡面，不压金条
- **闹钟**：快捷按钮（15分钟 / 30分钟 / 1小时 / 2小时）只启动一次性快速倒计时，不新增闹钟卡；页脚表单自定义添加（标签/时间），行卡开关、8 个圆按钮切换单次/星期循环、Trash 删除；单次到点删卡，程序重启后 5s 补提醒
- **窗口**：默认 960×720，最小 560×420，无上限；启动时若宽或高超出屏幕可用值，直接用 560×420 启动；之后不再限制；星盘常驻（最小 120），页头按高 560 + 右栏实测宽跌落，抽屉 ≥760 固定 350、<760 全宽
- **托盘**：关闭按钮隐藏到托盘后台驻留；右键弹出菜单（显示窗口 / 隐藏到托盘 / 退出），双击托盘图标还原。托盘创建失败时关闭按钮直接保存退出，避免隐藏后无恢复通道
- **全局热键**：Ctrl+S 保存 / Ctrl+Q 退出（窗口失焦亦生效）

### 配置与日志

- 用户配置：exe 同目录 `config/user_config.json`（倍率/城市/hero/倒计时/闹钟/窗口几何；`cargo run` 下落 `rs/target/debug/config/`）
- 运行日志：exe 同目录 `.logs/`（按日独立文件 + 崩溃栈；`cargo run` 下落 `rs/target/debug/.logs/`）

## 项目结构

```

rs/ # cargo workspace 根（全部命令在此执行）
├── Cargo.toml # [workspace] members = ["crates/*"] + 统一依赖版本
├── rust-toolchain.toml / rustfmt.toml / clippy.toml
├── ci.ps1 # 四关卡本地 CI（fmt / clippy / test / 依赖树）
├── README.md # Rust 工程房规与结构说明
├── config/static/ # 应用静态配置（零硬编码 token）
│ ├── base.json # 应用参数 + version（版本单一来源）
│ ├── ui.json # 字体/布局 tokens/颜色
│ ├── holidays.json # 法定节假日（逐年导出）
│ └── continents.json # 国家/地区 → 大洲映射（世界页第二行）
├── data/ # weather_codes 生产；timezones 仅测试/数据表校验
├── assets/world_cache.sqlite # 世界时钟城市主表（预置 SQLite，291 城；天气跟随 hero 取坐标）
├── crates/
│ ├── accel-core/ # 纯业务（零 GUI 依赖，CI 强制）
│ │ └── src/ # interface/types/time_dilation/chinese_calendar/weather/
│ │ # alarm/settings/static_config/audio/data/util/world_search
│ └── accel-app/ # egui 前端
│ └── src/ # window/bus/theme/logging/font_profile/layout_probe/text_probe/lib/main.rs
│ ├── pages/ # 五页（clock/countdown/world/weather/alarm）+ 设置抽屉
│ ├── widgets/ # 自绘控件（digits/icons/dock/page_header/field/switch/primary_button/
│ │ # empty/rate_strip/slider/toast/box_stack/interaction/list_scroll/motion/
│ │ # ring_glow/scroll_kit/text_fit/text_ink/text_metrics/tooltip）
│ ├── tools/ # 展示运算纯函数
│ └── platform/ # 系统集成（tray/notify/hotkey）
├── assets/ # 托盘图标/窗口图标；fonts/（MiSans Regular/Medium/Semibold 子集 + Barlow Medium 数字族）
└── .logs/ # 运行日志（gitignore）

```

## 依赖

主要 crates（完整清单见 `rs/Cargo.toml`）：

| 领域     | 依赖                                                              |
| -------- | ----------------------------------------------------------------- |
| GUI      | eframe(glow) / egui / egui_plot / image                           |
| 后端     | tokio / reqwest(rustls) / chrono / chrono-tz / lunar_rust / rodio |
| 序列化   | serde / serde_json                                                |
| 日志     | tracing / tracing-subscriber / tracing-appender                   |
| 系统集成 | tray-icon / global-hotkey / tauri-winrt-notification / windows    |
| 测试     | httpmock                                                          |

## 贡献指南

欢迎各类贡献，包括 Bug 修复、功能开发、文档优化等。

1. Fork 本仓库
2. 创建特性分支（`git checkout -b feature/xxx`）
3. 提交前跑 `pwsh rs/ci.ps1` 四关卡全绿
4. 提交修改（提交信息规范见 `AGENTS.md`）
5. 推送分支并发起 Pull Request

## 常见问题

### Q1：加速倍率设置为多少最合适？

A：默认值为 2x，可在 1x 到 365x 之间调节。例如 2x 表示加速世界的一天等于现实 12 小时，365x 表示现实 1 天等于加速 1 年。建议从默认值开始逐步调整。

### Q2：关闭程序后设置会丢失吗？

A：不会。倍率、城市、世界时钟 hero、闹钟等设置自动保存到 exe 同目录 `config/user_config.json`（`cargo run` 下在 `rs/target/debug/config/`），下次启动自动恢复。

### Q3：支持查看哪些城市的天气？

A：天气城市跟随世界页 hero——hero 选中的城市（内置 291 城或自定义城市）就是天气城市，无需在天气页另行选择。天气数据来自 Open-Meteo 免费 API，无需 API Key。网络有代理时直连与代理并发竞速，先成功者优先（Windows Internet Settings / `HTTPS_PROXY`）；每次拉取前重读代理，开关代理无需重启。设置 → 使用代理服务器可关闭代理（仅直连）或填写指定代理服务器；冷启动先显示磁盘缓存，首帧后后台更新。程序打开时强制刷新一次，运行期间每 30 分钟自动刷新；两通道都失败时保留上次数据；天气页不显示错误行、只写日志，当前城市失败仍弹应用内 toast，按 5 秒/15 秒/30 秒/1 分钟/2 分钟快速重试，仍失败转 10 分钟长周期。世界时钟页可搜索 SQLite 主表 291 城（中文/英文/拼音），国内表外城市可通过 Open-Meteo geocoding 添加；结果落 `world_cache.sqlite`。

### Q4：如何让程序在后台运行？

A：点击窗口关闭按钮即隐藏到系统托盘驻留；托盘右键菜单或双击图标可还原窗口，菜单"退出"才真正结束进程。若系统托盘不可用（创建失败），关闭按钮会直接保存并退出，不会隐藏到无恢复通道的状态。

### Q5：倒计时支持哪些目标？

A：任意名称 + 目标时刻。时刻支持 `2027`（当年 1 月 1 日 00:00）、`2027-2`（2 月 1 日）、`2027-2-6`、`3-3`（下一次 3 月 3 日）以及完整 `2027-2-6 08:30`；过去时间不接受。另自动派生当年/次年法定节假日与传统节日，未设置时默认下一个春节。

### Q6：窗口很小时星盘会消失吗？

A：不会。星盘常驻，最小 120px；窗口变矮时先压星盘，页头按高 560 + 右栏实测宽决定两行/一行，完整行放不下时退化为短农历。抽屉页在 ≥760 宽时固定 350px，<760 宽时全宽显示；启动时如果窗口宽或高超出屏幕可用值，直接用最小 560×420 启动，之后不再限制。

### Q7：换一台没有 Bahnschrift 的电脑，数字会变吗？

A：不会。数字族已改为 Barlow Medium（SIL OFL 1.1），与 MiSans 一样编译期内嵌，不再依赖 Windows 系统字体；设置 → 关于 → 字体可查。

## 维护者

- 作者：[pyapple12](https://github.com/pyapple12)
- 邮箱：takechance_bao@188.com

## 许可证

本项目基于 [MIT 许可证](./LICENSE) 开源，允许自由使用、修改、分发与再许可，只需保留版权声明与许可声明。
