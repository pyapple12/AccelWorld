# 天宫时计 AccelWorld 使用说明

以《加速世界》为灵感的加速时钟——把现实时间按 1×–365× 的倍率加速，单环星盘常驻，农历 / 节气 / 世界时钟 / 天气 / 倒计时 / 闹钟收进右侧抽屉；深色「子夜星图」主题 + 飞天背景 + 六角星芒。

---

## 快速上手

1. 把 `AccelWorld.exe` 放到任意文件夹（建议单独建一个，如 `D:\AccelWorld\`）；
2. 双击运行——首次启动会在 exe 同级自动创建 `config\` 与 `.logs\`（设置与日志），世界城市缓存写入 `world_cache.sqlite`；
3. 主仪出现后，拖动底部倍率条或按方向键调节 1×–365×。

> 绿色单文件版，无需安装；换电脑 = 整个文件夹拷走。

## 日常使用

### 主仪与倍率

- **单环星盘**：时 / 分 / 秒三针走现实时间，第四根黄针走加速时刻；左右 AM/PM 胶囊跟随现实半日亮起；
- **金圈**：按加速日进度从 2px 长到 10px，颜色走色谱并带光晕；
- **倍率**：拖动 360px 短条或按方向键，整数档 1×–365×；365× 时现实 1 天 = 加速 1 年；
- **盘下读数**：「第 001 天 + 当天时间」与「现实」并排。

### 世界时钟

- 顶部固定 hero：城市名 + 大号 24h 时间 + 日期周几 + 时区偏移；
- 下方 291 城列表（12 中国 + 279 境外），城市行常显 pin，点击替换 hero；hero 不能直接删除，先 pin 新城市；
- 底部搜索支持中文 / 英文 / 拼音；国内表外城市走 Open-Meteo geocoding，境外只用本地城市表。

### 天气

- 天气城市跟随世界页 hero，没有独立城市下拉或刷新按钮；打开程序强制刷新，运行期每 30 分钟自动刷新；
- 当前 / 24 小时折线 / 周范围条；数据来自 Open-Meteo 免费 API，无需 Key；
- 设置 → 使用代理服务器可开关代理并填写地址；开启后直连与代理并发竞速，先成功者胜出；
- 冷启动先显示磁盘缓存，首帧后后台更新；失败保留旧值、只写日志，当前城市失败仍弹应用内 toast。

### 倒计时

- hero 与近期节日固定在上方，目标卡列表独立滚动；
- 目标支持 `2027` / `2027-2` / `2027-2-6` / `3-3` / 完整时分；过去时间拒绝；
- 页脚表单新增目标，回车与「添加」等价；Trash 两步移除。

### 闹钟

- 快捷按钮（15 分钟 / 30 分钟 / 1 小时 / 2 小时）只启动一次性快速倒计时，不新增闹钟卡；
- 页脚表单自定义添加（标签 / 时间）；行卡开关、8 个圆按钮切换单次 / 星期循环、Trash 两步删除；
- 单次到点删卡；程序启动与系统睡眠恢复后补提醒。

### 设置

- 主题只读（深色「子夜星图」）、减少动效开关、代理开关 + 代理字段、关于三行；
- 整页不滚动，高度不足按关于标题 → 字体 → 数据来源 → 尾签间隔逐档跌落。

### 托盘

- 关闭按钮 = 隐藏到托盘后台驻留；右键菜单（显示窗口 / 隐藏到托盘 / 退出），双击托盘图标还原；
- 托盘创建失败时关闭按钮直接保存退出，避免隐藏后无恢复通道；
- 本版暂不注册全局热键（快捷键方案未定）；托盘菜单仍可退出。

### 窗口

- 默认 960×720，最小 560×420，无上限；
- 星盘常驻，最小 120px；抽屉页在 ≥760 宽时固定 350px，<760 宽时全宽显示。

### 备份与迁移

拷走 exe 同级的 `config\`、`.logs\` 与 `world_cache.sqlite` 即可（设置 + 日志 + 世界城市缓存）。删除 `config\user_config.json` 会回到默认设置。

### 系统要求

Windows 10 / 11（64 位）。exe **未签名**，Windows SmartScreen 可能提示；选择「更多信息 → 仍要运行」即可。绿色版无需安装，也不写入系统目录。

---

## 更新日志

### v0.7.0（2026-12-09）

- **正式版无控制台**：release 构建使用 Windows GUI 子系统，双击 `AccelWorld.exe` 只显示主窗口；debug 仍保留控制台；
- **绿色版目录**：日志写 exe 同目录 `.logs/`，配置 `config/user_config.json`，城市缓存 `world_cache.sqlite`；
- **发布**：正式版不再标记 prerelease；版本代码 0.7.0.1 / Git tag `v0.7.0`；
- **关闭项**：N8 无障碍与高 DPI（AccessKit / 200% / 多显示器 / 真实 hover）作废，不排期；
- **已知**：exe 未签名；仅提供 Windows 10/11 64 位。

### v0.6.9（2026-12-06）

- **中英双语**：新增 `zh-CN` / `en-US` 界面；设置页语言行三按钮「系统 / 中文 / 英文」（英文 `SYS / CN / EN`），系统模式每次启动跟随系统，中文/英文永久固定；
- **金圈跨日**：日界 1 秒从尾色平滑过渡回首色，不再硬切；
- **错误短文案**：保存失败 / 网络不可用 / 输入无效等短句，原始错误只进日志；
- **本地化**：世界城市主副名、天气描述、日期周几按语言切换；公共节日使用短英文名；英文世界搜索隐藏 country/admin1；农历等无英文 API 的内容回退中文；
- **闹钟细节**：时间支持 `12` / `930` / `0920` / `9：12` / `1234` / `12：34` 与全角半角；英文重复圆按钮 10px + Latin 盒；未命名默认标签显示 `New alarm`；
- **其他**：中文「加速」显示为「天宫」；空态虚线内缩 1px；天气底部留白 20px；英文标签沿用中文文字盒，布局几何零变化；
- **已知**：英文垂直观感可能略偏；功能与观感仍会迭代；exe 未签名；仅提供 Windows 10/11 64 位。

### v0.6.8 Alpha（2026-12-06）

- **应用图标管线**：单一 SVG 星环时计母版，生成五档 PNG 与多帧 ICO；窗口 / 任务栏 / Alt+Tab / 托盘统一新图标，ICO 首帧 64、按 DPI 取帧；
- **时钟页飞天背景**：cover 居中铺满客户区（含坞带），25% 透明度；坞带不铺底色，坞 pill 保持不透明；
- **星点背景**：120 个随机星点，每轮随机 5 颗六角星芒；GPU 单 draw call，背景 alpha 遮罩避开人物 / 飘带 / 祥云；
- **发布**：首个 Alpha 绿色包 `AccelWorld_v0.6.8_win_x64.zip`，内含 `AccelWorld.exe` + `README.md`；
- **已知**：Alpha 阶段功能与观感仍会调整；exe 未签名；仅提供 Windows 10/11 64 位。

---

天宫时计 V0.7.0（代码版本 0.7.0.1）· 仅用于学习与交流

---

# AccelWorld — User Guide

An acceleration clock inspired by _Accel World_: real time is scaled by 1×–365×, with a single-ring astrolabe always on screen and lunar calendar / solar terms / world clock / weather / countdown / alarms tucked into a right-side drawer. Dark "midnight star map" theme + flying apsara background + hexagonal star sparkles.

---

## Quick start

1. Put `AccelWorld.exe` in any folder (e.g. `D:\AccelWorld\`);
2. Double-click it — the first launch creates `config\` and `.logs\` next to the exe (settings and logs); the world-city cache is written to `world_cache.sqlite`;
3. Drag the rate strip at the bottom, or use the arrow keys, to set 1×–365×.

> Portable single-exe build, no installer. To move machines, just copy the whole folder.

## Everyday use

### Main dial and rate

- **Single-ring dial**: hour / minute / second hands follow real time; a fourth yellow hand follows accelerated time; the AM/PM capsules light up with the real half-day;
- **Gold ring**: grows from 2px to 10px with the accelerated-day progress and shifts through a colour spectrum with a glow;
- **Rate**: drag the 360px strip or use the arrow keys; integer steps 1×–365×; at 365× one real day equals one accelerated year;
- **Readout**: "Day 001 + current time" and "real time" sit side by side under the dial.

### World clock

- A fixed hero at the top: city name + large 24h time + date / weekday + timezone offset;
- A 291-city list below (12 in China + 279 overseas); every row shows a pin, and clicking a row replaces the hero; the hero cannot be deleted directly — pin a new city first;
- Search supports Chinese / English / pinyin; Chinese cities outside the main table use Open-Meteo geocoding, overseas cities use the local table only.

### Weather

- The weather city follows the world-clock hero; there is no separate city picker or refresh button. It refreshes on launch and every 30 minutes while running;
- Current conditions / 24-hour line / weekly range bars; data from the free Open-Meteo API, no key required;
- Settings → use proxy can enable a proxy and set its address; direct and proxy channels race, first success wins;
- Cold start shows the disk cache first and updates in the background; failures keep the old values and only write logs, while a failure for the current city still shows an in-app toast.

### Countdown

- The hero and upcoming festivals stay pinned on top; the target-card list scrolls independently;
- Targets accept `2027` / `2027-2` / `2027-2-6` / `3-3` / full date-time; past times are rejected;
- The footer form adds a target; Enter is equivalent to "Add"; Trash removes in two steps.

### Alarms

- Quick buttons (15 min / 30 min / 1 h / 2 h) start a one-off quick countdown without adding an alarm card;
- The footer form adds custom alarms (label / time); each row has a switch, eight round repeat buttons (once / weekday loop) and a two-step Trash;
- One-off alarms delete themselves after firing; alarms missed while the app was closed or the system slept are caught up on launch.

### Settings

- Read-only theme (dark "midnight star map"), reduce-motion switch, proxy switch + proxy field, and three about rows;
- The page never scrolls; when height is short it degrades in order: about title → font → data source → footer gap.

### Tray

- Closing the window hides it to the tray; right-click for the menu (show window / hide to tray / quit), double-click the tray icon to restore;
- If the tray cannot be created, the close button saves and quits directly, so the window can never be hidden without a way back;
- Global hotkeys are paused in this release (shortcut scheme undecided); the tray menu still quits.

### Window

- Default 960×720, minimum 560×420, no upper limit;
- The dial is always present, minimum 120px; drawer pages are a fixed 350px at ≥760 wide and full-width below 760.

### Backup and migration

Copy `config\`, `.logs\` and `world_cache.sqlite` next to the exe (settings + logs + world-city cache). Deleting `config\user_config.json` restores the default settings.

### Requirements

Windows 10 / 11 (64-bit). The exe is **unsigned**, so Windows SmartScreen may warn; choose "More info → Run anyway". The portable build needs no installer and writes nothing into system directories.

---

## Changelog

### v0.7.0 (2026-12-09)

- **Console-free release**: the release build uses the Windows GUI subsystem and shows only the main window; the debug build keeps the console;
- **Portable layout**: logs live in `.logs/` next to the exe, settings in `config/user_config.json`, and the world-city cache in `world_cache.sqlite`;
- **Release**: stable releases are no longer marked prerelease; code 0.7.0.1 / Git tag `v0.7.0`;
- **Closed**: N8 accessibility and high DPI (AccessKit / 200% / multi-monitor / real hover) is cancelled and unscheduled;
- **Known**: the exe is unsigned; Windows 10/11 64-bit only.

### v0.6.9 (2026-12-06)

- **Bilingual UI**: `zh-CN` / `en-US`; the Settings language row has System / Chinese / English (`SYS` / `CN` / `EN` in the English UI), System follows the OS on every launch while Chinese/English stay fixed;
- **Midnight ring**: the gold ring eases from the end colour back to the start colour over one second at midnight;
- **Short error copy**: save failed / network unavailable / invalid input, with raw details kept in the log;
- **Localisation**: world city names, weather descriptions and dates follow the UI language; public holidays use short English names; English world search hides country/admin1; lunar content without an English API falls back to Chinese;
- **Alarm details**: time accepts `12` / `930` / `0920` / `9:12` / `1234` / `12:34` plus full-width/half-width input; English repeat circles use 10px + Latin boxes; an unnamed alarm shows `New alarm`;
- **Also**: Chinese clock labels use 天宫; the empty-state dashed border is inset by 1px; weather leaves a 20px bottom gap; English labels keep the Chinese text boxes with unchanged geometry;
- **Known**: English vertical placement may feel slightly off; features and visuals will keep evolving; the exe is unsigned; Windows 10/11 64-bit only.

### v0.6.8 Alpha (2026-12-06)

- **App icon pipeline**: one SVG astrolabe-clock master, five PNG sizes and a multi-frame ICO; window / taskbar / Alt+Tab / tray all use the new icon, with a 64px first ICO frame and per-DPI frame selection;
- **Flying-apsara background**: cover-cropped and centred across the full client area (including the dock band), 25% opacity; the dock band has no fill and the dock pills stay opaque;
- **Star field**: 120 random stars with 5 hexagonal sparkles per round; one GPU draw call, with a background alpha mask that keeps stars off the figure / ribbons / clouds;
- **Release**: first Alpha portable package `AccelWorld_v0.6.8_win_x64.zip`, containing `AccelWorld.exe` + `README.md`;
- **Known**: Alpha-stage features and visuals will keep changing; the exe is unsigned; Windows 10/11 64-bit only.

---

AccelWorld V0.7.0 (code version 0.7.0.1) · For learning and exchange only
