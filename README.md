# ⏳ AccelWorld —— 天宫时计

**简体中文** | [English](#english)

[![CI](https://github.com/pyapple12/AccelWorld/actions/workflows/rs-ci.yml/badge.svg)](../../actions/workflows/rs-ci.yml)
[![Version](https://img.shields.io/badge/Version-0.7.0.1-blue.svg)](../../releases)
[![Platform](https://img.shields.io/badge/Platform-Windows_10%2F11-0078D6.svg)](#下载)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](rs/rust-toolchain.toml)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Stars](https://img.shields.io/github/stars/pyapple12/AccelWorld?label=Stars)](../../stargazers)
[![Downloads](https://img.shields.io/github/downloads/pyapple12/AccelWorld/total?label=Downloads)](../../releases)

<!-- 待补：应用截图（放 docs/preview.png 后启用）
<p align="center">
  <img src="docs/preview.png" alt="天宫时计 —— 深色星图与飞天背景" />
</p>
-->

---

## 中文版

一款以《加速世界》为灵感的桌面加速时钟：把现实时间按 1×–365× 的倍率加速，单环星盘常驻，农历 / 节气 / 世界时钟 / 天气 / 倒计时 / 闹钟收进右侧抽屉。深色「子夜星图」主题 + 飞天背景 + 六角星芒；Rust + egui/eframe 实心桌面 UI。

> 0.6.0.0 为 Python（PyQt6 + Fluent Widgets）版定版；本仓库已用 Rust 完成引擎重构与 UI 重塑，Python 版归档于 `.archived/`（git 忽略，仅供 golden 夹具再生）。

### ✨ 功能亮点

- ⏱ **时间膨胀** —— 1×–365× 整数倍率，默认 2×；365× 时现实 1 天 = 加速 1 年，拖动短条或按方向键即生效
- 🕰 **单环星盘** —— 时 / 分 / 秒三针走现实，第四根黄针走加速时刻；AM/PM 胶囊跟随现实半日，金圈按加速日进度生长并走色谱光晕；跨日 1 秒平滑回首色
- 🌐 **中英双语** —— 首发 zh-CN / en-US；设置页语言行三按钮「系统 / 中文 / 英文」，系统模式每次启动跟随系统，中文/英文永久固定；农历等无英文 API 的内容回退中文原文
- 🌙 **农历与节气** —— 天干地支年、生肖、月相、节气、公历节日、财神方向；页头 hover 展开周数 / 节日 / 宜忌
- 🌏 **世界时钟** —— 固定 hero + 291 城列表（12 中国 + 279 境外）；城市行常显 pin，点击替换 hero；搜索支持中文 / 英文 / 拼音
- 🌤 **天气** —— 城市跟随世界页 hero；Open-Meteo 免费 API；24 小时折线 + 周范围条；30 分钟自动刷新；代理直连并发竞速；冷启动先显缓存
- ⏳ **倒计时** —— hero 与近期节日固定，目标卡独立滚动；支持 `2027` / `2027-2` / `2027-2-6` / `3-3` / 完整时分
- ⏰ **闹钟** —— 多闹钟、单次 / 星期循环、快速一次性倒计时、系统通知、启动与睡眠补提醒、两步删除；时间支持 `12` / `930` / `0920` 与全角半角简写
- 🛰 **托盘** —— 关闭隐藏到托盘；右键菜单 / 双击还原；本版暂不注册全局热键（快捷键方案未定），托盘菜单仍可退出
- 🎒 **绿色便携** —— 设置 `config/user_config.json`、日志 `.logs/`、城市缓存 `world_cache.sqlite` 全部在 exe 同级；release 构建使用 Windows GUI 子系统，双击不弹控制台
- 🎨 **视觉** —— 深色「子夜星图」、飞天背景 25% 透明、120 随机星点 + 每轮 5 颗六角星芒、三档字重、可一键减少动效

### 📥 下载

从 [Releases](../../releases) 下载 `AccelWorld_v0.7.0_win_x64.zip`，解压到任意目录，双击 `AccelWorld.exe` 即用——绿色版、无需安装，release 版无控制台。首次运行会在 exe 同级创建 `config\` 与 `.logs\`，世界城市缓存写入 `world_cache.sqlite`。详见随包 `README.md`。

> ⚠️ exe 未签名，Windows SmartScreen 可能提示；仅提供 Windows 10 / 11 64 位。

### 🕹️ 快速上手

1. 解压 zip 到任意目录；
2. 双击 `AccelWorld.exe`；
3. 拖动底部倍率条或按方向键，设定 1×–365×；
4. 底部仪器坞切换倒计时 / 世界 / 天气 / 闹钟，齿轮打开设置。

### 🧱 技术栈

| 层      | 选型                                                           | 说明                                                    |
| ------- | -------------------------------------------------------------- | ------------------------------------------------------- |
| 🖥️ GUI  | eframe / egui 0.37 + glow                                      | 实心桌面 UI，自绘控件与 GPU 星点                        |
| 🧠 核心 | 纯 Rust——时间膨胀 / 农历干支 / 天气 / 闹钟 / 配置 / 数据表     | `accel-core` 零 GUI 依赖，可脱离 egui 单测              |
| 🗄️ 存储 | SQLite（rusqlite）+ JSON                                       | 291 城 `world_cache.sqlite` + `config/user_config.json` |
| 🌐 网络 | reqwest（rustls）+ Open-Meteo                                  | 直连 / 代理并发竞速，缓存优先，失败保留旧值             |
| 🔤 字体 | MiSans + Barlow Medium                                         | 编译期内嵌，三档字重 + 等宽数字族                       |
| 🛰️ 系统 | tray-icon / global-hotkey / tauri-winrt-notification / windows | 托盘、系统通知、窗口图标（全局热键本版暂停）            |
| 📝 日志 | tracing + tracing-appender                                     | 本地时区 `.logs/` 按日滚动                              |
| 🧪 测试 | cargo test + httpmock                                          | core 单测 + app 单测 + 天气 mock                        |

### 🛠️ 开发

```powershell
cd rs

cargo run -p accel-app                # 开发运行（真窗）
cargo build --release -p accel-app    # 发布构建（rs/target/release/accel-app.exe）
pwsh ci.ps1                           # 四关卡：fmt / clippy / test / core 依赖树
```

> 🔧 需要 Rust stable 与 Windows MSVC 链接器（VS Build Tools，含 C++ 工作负载）。GUI 冒烟、UI 截图探针与布局探针见 `AGENTS.md`。

### 🏗️ 架构一句话

`accel-core` 纯业务、零 GUI 依赖；`accel-app` 只做 egui 渲染与系统集成。UI 写操作走 `interface` 的 `FrontendCommand` / `BackendEvent` 总线，core 不感知 egui；业务参数全部来自 `rs/config/static/*.json`。

### 🎯 项目目标（除产品外）

- **Rust 桌面实践**：core / app 双 crate 单向依赖，core 可脱离 GUI 单测。
- **UI 盒子体系**：文字盒 / 图标盒 / 星盘盒统一基准，视觉走查以截图探针 + 桌面实测为准。
- **零硬编码**：倍率范围、窗口几何、颜色、日志路径等全部落静态 JSON。

### 📁 项目结构

```text
AccelWorld/
├── rs/                          # 🦀 cargo workspace 根（全部命令在此执行）
│   ├── Cargo.toml               # workspace members + 统一依赖版本
│   ├── rust-toolchain.toml      # stable 工具链
│   ├── rustfmt.toml / clippy.toml
│   ├── ci.ps1                   # 四关卡本地 CI（fmt / clippy / test / 依赖树）
│   ├── config/static/           # ⚙️ 静态配置（零硬编码 token）
│   │   ├── base.json            # 应用参数 + version（版本单一来源）
│   │   ├── ui.json              # 字体 / 布局 / 颜色
│   │   ├── i18n/                # 中英词条（zh-CN.json / en-US.json，build.rs 生成 Keys）
│   │   ├── holidays.json        # 法定节假日
│   │   └── continents.json      # 国家/地区 → 大洲
│   ├── data/                    # 数据表（weather_codes / weather_codes_en 生产；timezones 测试）
│   ├── crates/
│   │   ├── accel-core/          # 🧠 纯业务（零 GUI 依赖，CI 强制）
│   │   │   └── src/             # interface / types / time_dilation / chinese_calendar /
│   │   │                        # weather / alarm / settings / static_config / audio / data / util / world_search
│   │   └── accel-app/           # 🖥️ egui 前端
│   │       ├── build.rs         # 版本注入 + 图标 / 版本资源
│   │       ├── app.rc           # RT_GROUP_ICON 32512
│   │       └── src/
│   │           ├── pages/       # 时钟 / 倒计时 / 世界 / 天气 / 闹钟 + 设置抽屉
│   │           ├── widgets/     # 自绘控件（digits / icons / dock / page_header / field /
│   │           │                # switch / primary_button / empty / rate_strip / slider / toast /
│   │           │                # box_stack / interaction / list_scroll / motion / ring_glow /
│   │           │                # scroll_kit / text_fit / text_ink / text_metrics / tooltip / star_glow）
│   │           ├── platform/    # 系统集成（tray / notify / hotkey（本版暂停） / window_icon）
│   │           └── tools/       # 展示运算纯函数
│   ├── assets/                  # 🎨 图标 / 飞天背景 / 字体 / world_cache.sqlite
│   └── target/                  # 构建缓存（gitignore）
├── release/                     # 📦 发布资产（README + notes 入库；exe / zip / hash gitignore）
├── .github/workflows/           # rs-ci.yml + release.yml
├── README.md                    # 本文件
├── AGENTS.md                    # 工程规范与协作纪律
├── z.plan.md                    # 方案与审计归档
├── x.progress.md                # 任务清单与进度
├── y.problems.md                # 已知问题
├── w.study.md                   # 项目分析
├── m.milestone.md               # 版本里程碑
├── t.hint.md                    # 经验复盘
├── u.UI_GLOSSARY.md             # UI 术语表
├── u.UI_MAP.html                # UI 标注指南
└── .agents/skills/              # 🤖 项目级 Agent 技能
```

### 🗺️ 路线图

- ✅ 0.6.0–0.6.7 —— Rust 重构、五页与系统集成、UI 盒体系、世界时钟 / 天气 / 闹钟、应用图标
- ✅ 0.6.8.2 —— 飞天背景 + 120 随机星点 + 每轮 5 颗六角星芒；本版暂停全局热键（代码版本）
- ✅ v0.6.8 Alpha —— 首个 GitHub Release 已发布（[Release](../../releases/tag/v0.6.8)）：tag 触发自动发版、VERSIONINFO、绿色 zip + SHA256
- ✅ 0.6.9.1 —— PL038 立项：金圈跨日 + 多语言方案（13 任务，英文沿用 CJK 盒型）
- ✅ 0.6.9.2 —— PL038 实施：中英双语（系统/中文/英文三按钮）、错误短文案、金圈跨日 1s 过渡、闹钟时间简写、公共节日短英文名
- ✅ v0.6.9 —— 正式版：中英双语 + 金圈跨日
- ✅ 0.7.0.1 —— release 构建切换 Windows GUI 子系统，双击不再弹控制台
- ✅ v0.7.0 —— 正式版：中英双语 + 金圈跨日 + 无控制台绿色包
- ⏳ 后续 —— 按 `m.milestone.md` 推进

### 📄 许可

以 [MIT License](LICENSE) 开源。

### 🧬 同作者

- [CapsulePulse](https://github.com/pyapple12/CapsulePulse) —— 玻璃质感的工作计时看板
- [CapsuleTODO](https://github.com/pyapple12/CapsuleTODO) —— 桌面清单

---

<a id="english"></a>

## English

An acceleration clock inspired by _Accel World_: real time is scaled by 1×–365×, with a single-ring astrolabe always on screen and lunar calendar / solar terms / world clock / weather / countdown / alarms tucked into a right-side drawer. Dark "midnight star map" theme + flying apsara background + hexagonal star sparkles, built with Rust + egui/eframe.

> 0.6.0.0 was the final Python (PyQt6 + Fluent Widgets) release; this repository has since completed a Rust engine rewrite and UI rebuild, with the Python version archived in `.archived/` (gitignored, kept only for golden-fixture regeneration).

### ✨ Highlights

- ⏱ **Time dilation** — integer rates from 1× to 365×, default 2×; at 365× one real day equals one accelerated year; drag the strip or use the arrow keys
- 🕰 **Single-ring dial** — hour / minute / second hands follow real time, a fourth yellow hand follows accelerated time; AM/PM capsules track the real half-day, and the gold ring grows with the accelerated-day progress through a colour-spectrum glow, then eases back to the start colour over 1 s at midnight
- 🌐 **Bilingual UI** — zh-CN / en-US; the Settings language row has System / Chinese / English (SYS / CN / EN in English), System follows the OS on every launch while Chinese/English stay fixed; lunar content without an English API falls back to Chinese
- 🌙 **Lunar calendar & solar terms** — sexagenary year, zodiac, moon phase, solar terms, public holidays and wealth-god direction; hover the header for week number / festivals / auspices
- 🌏 **World clock** — fixed hero + 291-city list (12 in China + 279 overseas); every row shows a pin, clicking a row replaces the hero; search in Chinese / English / pinyin
- 🌤 **Weather** — city follows the world-clock hero; free Open-Meteo API; 24-hour line + weekly range bars; 30-minute auto refresh; direct and proxy channels race; cold start shows the disk cache first
- ⏳ **Countdown** — hero and upcoming festivals stay pinned, target cards scroll independently; accepts `2027` / `2027-2` / `2027-2-6` / `3-3` / full date-time
- ⏰ **Alarms** — multiple alarms, once / weekday repeat, one-off quick countdown, system notifications, catch-up after launch or sleep, two-step delete; time accepts `12` / `930` / `0920` plus full-width/half-width shorthand
- 🛰 **Tray** — closing hides to the tray; right-click menu / double-click restore; global hotkeys are paused in this release (shortcut scheme undecided), and the tray menu still quits
- 🎒 **Portable** — `config/user_config.json`, `.logs/` and `world_cache.sqlite` all live next to the exe; the release build uses the Windows GUI subsystem, so double-clicking shows no console
- 🎨 **Visuals** — dark "midnight star map", 25%-opacity flying-apsara background, 120 random stars with 5 hexagonal sparkles per round, three font weights, one-switch reduced motion

### 📥 Download

Grab `AccelWorld_v0.7.0_win_x64.zip` from [Releases](../../releases), unzip anywhere, and run `AccelWorld.exe` — portable, no installer, and no console window in the release build. The first launch creates `config\` and `.logs\` next to the exe; the world-city cache is written to `world_cache.sqlite`. See the bundled `README.md` for details.

> ⚠️ The exe is unsigned, so Windows SmartScreen may warn; Windows 10 / 11 64-bit only.

### 🕹️ Quick Start

1. Unzip into any folder;
2. Double-click `AccelWorld.exe`;
3. Drag the rate strip at the bottom, or use the arrow keys, to set 1×–365×;
4. Use the bottom dock for countdown / world / weather / alarms, and the gear for settings.

### 🧱 Built With

| Layer      | Choice                                                                   | Why                                                                      |
| ---------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------ |
| 🖥️ GUI     | eframe / egui 0.37 + glow                                                | Solid desktop UI, custom widgets and GPU star field                      |
| 🧠 Core    | Pure Rust — dilation / lunar calendar / weather / alarms / config / data | `accel-core` has zero GUI dependencies and is directly testable          |
| 🗄️ Storage | SQLite (rusqlite) + JSON                                                 | 291-city `world_cache.sqlite` + `config/user_config.json`                |
| 🌐 Network | reqwest (rustls) + Open-Meteo                                            | Direct / proxy race, cache first, keep old values on failure             |
| 🔤 Fonts   | MiSans + Barlow Medium                                                   | Compiled-in, three weights + tabular digits                              |
| 🛰️ System  | tray-icon / global-hotkey / tauri-winrt-notification / windows           | Tray, notifications, window icon (global hotkeys paused in this release) |
| 📝 Logging | tracing + tracing-appender                                               | Local-time `.logs/` with daily rotation                                  |
| 🧪 Tests   | cargo test + httpmock                                                    | Core unit tests + app unit tests + weather mocks                         |

### 🛠️ Develop

```powershell
cd rs

cargo run -p accel-app                # dev run (real window)
cargo build --release -p accel-app    # release build (rs/target/release/accel-app.exe)
pwsh ci.ps1                           # four gates: fmt / clippy / test / core dependency tree
```

> 🔧 Requires the Rust stable toolchain and the Windows MSVC linker (VS Build Tools with the C++ workload). GUI smoke, UI screenshot probe and layout probes are documented in `AGENTS.md`.

### 🏗️ Architecture in One Line

`accel-core` is pure business logic with zero GUI dependencies; `accel-app` only renders with egui and integrates with the system. UI writes go through the `interface` `FrontendCommand` / `BackendEvent` bus, core never sees egui, and every business parameter lives in `rs/config/static/*.json`.

### 🎯 Goals (Beyond the Product)

- **Rust desktop practice** — a two-crate, one-way dependency: core stays GUI-free and directly unit-testable.
- **A box-based UI system** — text boxes / icon boxes / dial boxes share one baseline; visual checks use screenshot probes plus real-desktop review.
- **Zero hard-coding** — rate range, window geometry, colours and log paths all come from static JSON.

### 📁 Project Structure

```text
AccelWorld/
├── rs/                          # 🦀 cargo workspace root (all commands run here)
│   ├── Cargo.toml               # workspace members + shared dependency versions
│   ├── rust-toolchain.toml      # stable toolchain
│   ├── rustfmt.toml / clippy.toml
│   ├── ci.ps1                   # four local CI gates (fmt / clippy / test / dependency tree)
│   ├── config/static/           # ⚙️ static config (zero hard-coded tokens)
│   │   ├── base.json            # app parameters + version (single source of truth)
│   │   ├── ui.json              # fonts / layout / colours
│   │   ├── i18n/                # zh-CN / en-US strings (build.rs generates Keys)
│   │   ├── holidays.json        # public holidays
│   │   └── continents.json      # country/region → continent
│   ├── data/                    # data tables (weather_codes / weather_codes_en in production; timezones for tests)
│   ├── crates/
│   │   ├── accel-core/          # 🧠 pure business logic (zero GUI deps, enforced by CI)
│   │   │   └── src/             # interface / types / time_dilation / chinese_calendar /
│   │   │                        # weather / alarm / settings / static_config / audio / data / util / world_search
│   │   └── accel-app/           # 🖥️ egui frontend
│   │       ├── build.rs         # version injection + icon / version resources
│   │       ├── app.rc           # RT_GROUP_ICON 32512
│   │       └── src/
│   │           ├── pages/       # clock / countdown / world / weather / alarms + settings drawer
│   │           ├── widgets/     # custom widgets (digits / icons / dock / page_header / field /
│   │           │                # switch / primary_button / empty / rate_strip / slider / toast /
│   │           │                # box_stack / interaction / list_scroll / motion / ring_glow /
│   │           │                # scroll_kit / text_fit / text_ink / text_metrics / tooltip / star_glow)
│   │           ├── platform/    # system integration (tray / notify / hotkey (paused) / window_icon)
│   │           └── tools/       # pure display helpers
│   ├── assets/                  # 🎨 icons / flying-apsara art / fonts / world_cache.sqlite
│   └── target/                  # build cache (gitignored)
├── release/                     # 📦 release assets (README + notes tracked; exe / zip / hash gitignored)
├── .github/workflows/           # rs-ci.yml + release.yml
├── README.md                    # this file
├── AGENTS.md                    # engineering rules & collaboration discipline
├── z.plan.md                    # specs and audit archive
├── x.progress.md                # task list and progress
├── y.problems.md                # known issues
├── w.study.md                   # project analysis
├── m.milestone.md               # version milestones
├── t.hint.md                    # retrospectives
├── u.UI_GLOSSARY.md             # UI glossary
├── u.UI_MAP.html                # UI map
└── .agents/skills/              # 🤖 project-built agent skills
```

### 🗺️ Roadmap

- ✅ 0.6.0–0.6.7 — Rust rewrite, five pages and system integration, box-based UI, world clock / weather / alarms, app icon
- ✅ 0.6.8.2 — flying-apsara background + 120 random stars with 5 hexagonal sparkles per round; global hotkeys paused (code version)
- ✅ v0.6.8 Alpha — first GitHub Release is live ([Release](../../releases/tag/v0.6.8)): tag-triggered automation, VERSIONINFO, portable zip + SHA256
- ✅ 0.6.9.1 — PL038 scoped: gold-ring midnight transition + localisation plan (13 tasks; English keeps CJK text boxes)
- ✅ 0.6.9.2 — PL038 delivered: zh-CN/en-US UI (System / Chinese / English buttons), short error copy, 1s gold-ring midnight transition, flexible alarm time input, short English holiday names
- ✅ v0.6.9 — full release: bilingual UI + gold-ring midnight transition
- ✅ 0.7.0.1 — release build switches to the Windows GUI subsystem, no console on double-click
- ✅ v0.7.0 — full release: bilingual UI + gold-ring midnight transition + console-free portable build
- ⏳ Next — follow `m.milestone.md`

### 📄 License

Released under the [MIT License](LICENSE).

### 🧬 Same Author

- [CapsulePulse](https://github.com/pyapple12/CapsulePulse) — a glassy work-time board
- [CapsuleTODO](https://github.com/pyapple12/CapsuleTODO) — a desktop todo list
