# AccelWorld 项目分析报告

> 2026-10-17 重做：项目已由 Python（PyQt6 + Fluent Widgets）重构为 Rust（egui + eframe/glow），本报告按 Rust 现役实现改写；Python 版分析随 `.archived/` 归档留档。
> 2026-10-23 UIR 更新：界面推倒重塑——玻璃管线/Acrylic 整体废弃，实心主题；UIR4 起为星盘主仪 + 悬浮仪器坞 + 抽屉页（本文 3.7 已按现役装配重写）。

---

## 1. 项目概述

cargo workspace 双 crate 桌面应用：基于加速倍率的时间膨胀时钟（egui 中英双语界面，zh-CN / en-US）。

```
[输入]   用户设定加速倍率（rate_min 1.0 - rate_max 365.0，来自 config/static/base.json）
[引擎]   accel-core::time_dilation 按倍率换算：加速时钟 1 秒 = 现实 1/rate 秒
[展示]   accel-app（egui + eframe/glow）：单环四针星盘主仪恒驻 + 悬浮仪器坞 + 抽屉页（页头/滚动/页脚）+ 设置抽屉（单强调色）
[周边]   农历干支节气 / 世界时钟 / 倒计时 / 天气（Open-Meteo）/ 闹钟 / 托盘（全局热键本版暂停）
[持久化] 用户配置 config/user_config.json（exe 同目录，FIX007.15 基准；倍率/主题/城市/世界 hero/倒计时/窗口几何/闹钟）；世界城市缓存 world_cache.sqlite（同目录）
```

- **时间膨胀**：`TimeDilation { rate, day_hours }`，标准一天总秒数 × rate = 加速一天总秒数，整数运算拆分时分秒；`now` 全参数化（无内部时钟，测试可注入）
- **中华元素**：lunar-rust 农历/干支/生肖/节气 + holidays.json 法定节假日 + 财神方位本地表
- **天气**：Open-Meteo 免费 API，天气城市跟随世界页 hero（291 城 SQLite/自定义城市坐标），WMO 天气代码映射，TTL 缓存 + 直连/代理并发竞速（设置 → 使用代理服务器：可关代理/指定地址）+ 冷启动缓存首屏 + 打开程序强制刷新 + 每 30 分钟自动刷新 + 失败 5 次快速重试（5/15/30/60/120s）后转 10 分钟长周期；天气页无 ScrollArea，内容超出抽屉内容区即裁掉
- **闹钟**：多闹钟（上限 max_alarms）、默认铃声、系统通知、去重键触发 + `Clock` 抽象（VirtualClock 可拨钟测试）；PL033 一次性快速闹钟：`AppInterface` 内存目标（不落盘、不生成闹钟卡），调度任务到点只触发一次；PL034 单次/星期切换、单次正常到点删卡、启动与睡眠补提醒
- **系统集成**：tray-icon 托盘菜单树、WinRT toast 通知（失败一律降级不崩）；global-hotkey 模块保留，当前 Alpha 暂停注册（快捷键方案未定）

## 2. 目录结构与模块职责

```
rs/                              # cargo workspace 根
  ci.ps1                         # 四关卡本地 CI（fmt / clippy / test / 依赖树零 egui）
  fixtures/                      # （已移除：不再维护 Python 对照夹具）
  config/static/                 # 应用静态配置（零硬编码）
    base.json                    # 应用参数 + version（版本单一来源）
    ui.json                      # 字体/布局 tokens/颜色
    holidays.json                # 法定节假日（历年导出）
    continents.json              # 国家/地区 → 大洲映射
  crates/accel-core/             # 纯业务 crate（零 GUI 依赖，CI 机器强制）
    src/interface.rs             # AppInterface（七域契约）+ FrontendCommand/BackendEvent 总线 + spawn
    src/types.rs                 # 协议类型转出（TimeInfo/WeatherData/Alarm/DTO/ThemePref/LunarParts）
    src/time_dilation.rs         # 时间膨胀引擎（公式对齐 Python，按日农历缓存 + 时辰现算）
    src/chinese_calendar.rs      # 农历/干支/生肖/节气/节日（lunar-rust + 常量表 + holidays.json）
    src/weather.rs               # 天气解析层 + 传输层（reqwest rustls + 按城 TTL 缓存 + 直连/代理并发竞速 + 冷启动缓存 + 阶梯重试）
    src/alarm.rs                 # Alarm 模型 + AlarmManager + 触发状态机 + Clock 抽象
    src/settings.rs              # 用户配置读写（serde + 字段白名单过滤 + 原子写）
    src/countdown_input.rs       # 倒计时输入语法解析（年/年月/年月日/月日/时分）
    src/world_search.rs          # 世界城市搜索 + SQLite 城市主表/缓存 + city_time
    src/day_cache.rs             # 农历日缓存（v3 结构化 parts）
    src/static_config.rs         # Static 单例（include_str 嵌入 + OnceLock + 域访问器）
    src/audio.rs                 # rodio 预设/自定义铃声播放
    src/data/                    # 数据表加载器（timezones 仅测试/weather_codes+WeatherKind/continents + 拼音工具；城市主表在 SQLite）
    src/util/                    # file_io（原子写/白名单）/ retry（泛型重试）
  crates/accel-app/              # egui 前端 crate
    src/main.rs / lib.rs         # 入口 + build.rs 注入版本（ACCELWORLD_VERSION）
    src/window.rs                # 主窗装配器（AppHandle：drain→窗口夹取→仪器坞→页总装→平台→节奏 + 截图/几何探针）
    src/font_profile.rs          # 字体组合参数表（盒高/基线/字宽）
    src/layout_probe.rs / text_probe.rs  # 布局盒/文字墨迹探针（环境变量门控）
    src/bus.rs                   # 信号总线（UiState 快照 + drain/apply + 命令出口）
    src/theme.rs                 # 设计系统（ui.json colors 实心色板 → Visuals 深色单板，仅深色定案）
    src/logging.rs               # tracing 本地日期滚动 + 本地时间戳 + panic hook 崩溃栈
    src/pages/                   # 五页（clock/countdown/world/weather/alarm）+ 设置抽屉（主题/开关/代理/关于）
    src/widgets/                 # 自绘控件（digits/icons/dock/page_header/field/switch/primary_button/empty/rate_strip/slider/toast/box_stack/interaction/list_scroll/motion/ring_glow/scroll_kit/text_fit/text_ink/text_metrics/tooltip）
    src/tools/                   # 展示运算纯函数（countdown 剩余时间/alarm_text/motion）
    src/platform/                # 系统集成（tray/notify/hotkey（本版暂停）/window_icon，非 Windows 桩化）
  assets/                        # world_cache.sqlite（291 城）+ icons/（SVG 母版、mk-icons.ps1、五 PNG + icon.ico）+ art/（飞天背景）+ fonts/
  .logs/                         # 运行日志（exe 同目录；cargo run 为 target/debug/.logs）

```

架构一句话：`accel-core（纯业务 + interface 契约 + 命令/事件总线）← accel-app（egui 前端）`，依赖单向；app 写操作经总线、只读可直取（A005 #12），core 不感知 egui（CI 关卡 4 机器强制）；`main.rs` 只做装配与运行时挂载。

## 3. 核心设计模式

### 3.1 应用静态配置层 — 编译期嵌入 + 单例

```rust
// static_config.rs：include_str! 编译期嵌入 + OnceLock 惰性初始化
pub struct Static { base: Value, ui: Value }
impl Static {
    pub fn get() -> &'static Static { /* get_or_init */ }
    pub fn base_f64(&self, key: &str) -> f64 { /* 缺键 panic 含键名 */ }
}
```

- base.json / ui.json 经 `include_str!` 嵌入二进制，运行期零文件依赖（便携 exe 自包含）
- 缺键/错型 panic 快速失败（附中文键名），对齐 Python `RuntimeError` 语义而不静默兜底
- 全项目零硬编码：倍率范围/周期/窗口几何/字体颜色/日志路径等一律 `Static::get().base_*()`

### 3.2 用户配置 — serde + 字段白名单过滤

- `UserConfig` 字段名与 Python 逐字一致（`time_dilation_rate`/`theme`/`last_city`/…），保证旧配置可读
- 经 `Option<Value>` 中间层逐字段过滤：类型不符/越界回退默认值 + warning 日志（等价 Python `dataclass_from_dict`）
- 写入走 `write_atomic`（`.{pid}.tmp` + rename，防半截文件）；损坏配置转存 `.bak` 并回退默认
- 倒计时目标双格式兼容：旧单值字符串 → 迁移为列表首项并回写新格式

### 3.3 时间膨胀引擎 — 参数化 now + 秒级缓存

```rust
pub fn time_info(&self, now: DateTime<Local>) -> TimeInfo {
    // day_start = now 本地当日 00:00 → elapsed=(now-day_start)×rate
    // accel = elapsed mod (day_hours×3600)（day_hours>24 时钟面扩展 HHH:MM:SS）
    // remaining = day_hours×3600 − elapsed；tick_ms = min(clock_tick_ms, 1000/rate)
}
```

- `now` 全参数化（无内部时钟）：测试可注入固定时刻，消除时间依赖
- 农历/中文日期按标准秒级缓存，标准/加速时间每次现算（对齐 Python 0.4.7.1 修复语义）
- 关键 ULP/边界由内联单测锚定；原 47 条 Python time 向量夹具已移除（`fixtures/` 归档）

### 3.4 闹钟服务 — 去重键 + 状态机 + Clock 抽象

- `Alarm` serde 结构与 Python 持久化逐字一致；`normalize()` 梳理脏值（repeat_days 强转/越界剔除/去重，时间 HH:MM 校验）
- `AlarmManager`：add（上限+去重）/remove/replace/toggle/from_dict_list（截断+过期禁用）；`should_trigger_on` 状态机逐行对齐 Python（一次性顺延/星期命中/过期不触发）
- `trait Clock`：`RealClock`（chrono::Local）/ `VirtualClock`（可拨）——调度循环经 `spawn_with_clock` 注入，拨钟即测触发
- PL034 重复与补提醒：行卡 8 圆按钮切换 `repeat_days`（空=单次，0–6=周一至周日）；循环→单次刷新 `created_at` 重新排期；单次正常触发删卡，循环保留；`last_run_at` 持久化，进程就绪后 5s 检查错过——单次删卡、循环保留，均补一次铃声+通知；睡眠唤醒按当前日期补当天错过
- PL033 一次性快速闹钟：闹钟页快捷按钮发 `StartQuickAlarm { duration_secs }`，`AppInterface` 仅持有内存 `quick_alarm_target`；调度任务每轮 `alarm_check_ms` 先 `take_due_quick_alarm`（原子取走，保证只触发一次）再检查列表闹钟；`QuickAlarmStarted { target }` 驱动 Hero 倒计时，`QuickAlarmTriggered { target }` 由 app bus 复用默认铃声 + 系统通知并清空；Hero 激活行 = “还剩” + `digits` 固定槽宽 `HH:MM:SS`；不写配置、不进 `AlarmManager`、重启不恢复

### 3.5 天气服务 — 跟随世界 hero + TTL 缓存 + 直连/系统代理并发竞速 + 30 分钟自动刷新

```rust
// hero 城市 → 主表坐标（SQLite city/自定义城市）→ 拼 URL → 直连/代理并发（先成功者）→ parse → 写缓存
pub async fn fetch_by_city(&self, city: &str, lat: f64, lon: f64, force: bool)
    -> Result<WeatherData, FetchErr>
```

- PL029：天气页无独立城市下拉/刷新——天气城市 = 世界页 hero；`default_city`（上海）只作无 hero 时兜底，启动读到 hero 后立即替换并强制拉取；hero 变更即切城；程序打开期间每 `weather_auto_refresh_s`（1800s）自动刷新；旧 17 城天气坐标表与 `SetWeatherCity` 退役
- PL029：daily 新增 `weather_code` 供周块行图标；标题“七日天气预测”，标题下 10px，日期后 10px 接图标盒（边长 token=12，行高 11.5，盒内居中），剩余宽度按 1:8:1 分给空隙与横线；温度负号槽/十位槽按本周是否出现负数/两位数动态生效；首块/指标三列内容水平居中
- PL031：周块按高度跌落——先 7→6→5→4→3 天，标题/范围跟随；3 日仍不足只压页头→hero、hero→体感、体感→折线三处 gap（`weather_degrade_gap_min`/`weather_degrade_gap_step` 控制，逐像素）；仍不足隐藏三日周块；hero 与体感三项不压缩，折线始终吃剩余高度
- PL032：天气页删除整页 ScrollArea 与 UI 错误行（失败只写日志、保留旧值；当前城市失败仍弹应用内 toast）；天气/设置等所有抽屉正文由 `Pages` 统一裁到抽屉内容区，超出即消失；Foreground 搜索弹层、背光、tooltip 属独立层，不在正文裁剪内
- `WeatherClient`：reqwest(rustls，禁重定向) + 按城缓存（仅存成功）+ `force` 清该城键 + 失败不缓存
- 解析层逐字段校验（存在→非 null→类型对→范围对），对 null/缺字段/错型整包 `Err`；hourly/daily 键缺失向后兼容空序列
- 网络策略（PL025/PL027/PL030）：用户设置优先（设置 → 使用代理服务器：关=仅直连；开+空=系统探测；开+地址=指定代理）；有代理时直连与代理**并发竞速**，先成功的 JSON 立即采用、落败侧 future drop；先失败则继续等另一侧；每次拉取前重读策略（URL 变化重建 client），开关/改地址无需重启；无代理时直连按 `weather_retries` 跑满（有代理时竞速轮每侧只发一次）；两通道都网络失败 → `interface` 按 `weather_retry_ladder_s`（5/15/30/60/120s）快速重试五次，耗尽回落 `weather_fail_retry_delay_s`（600s）长周期；主动刷新/切城开启新链（epoch），旧链作废；成功清零阶梯
- 冷启动（PL027/PL029）：`fill_startup_snapshot` 先按 hero 读 `weather_cache/` 磁盘快照上屏；`window::weather_tick` 在首帧后发强制首拉，天气不占启动关键路径；缓存缺失时首帧空白，等异步首拉
- 超时：`weather_timeout_s=15` + `weather_connect_timeout_s=5`；失败日志展开 `Error::source` 链，区分超时/连接重置；竞速落败侧失败降为 debug，双失败才保留 WARN
- `trait IsRetryable` 区分网络类（可重试）与解析类（立即返回）；httpmock 五路径 + 竞速胜出/双通道失败集成断言

### 3.6 前后端解耦 — interface 七域 + 命令/事件总线

- `AppInterface`：world/weather/settings 等各域持有（Arc），提供同步查询（拉）+ 命令/事件通道（推）
- `FrontendCommand`（UI 意图：SetRate/ApplyRate/AddAlarm/AddWorldCityEntry/AddCountdownTarget/SetWeatherProxy/Quit…）与 `BackendEvent`（后端事实：Tick/WeatherUpdated/AlarmTriggered/ConfigSaved…）全变体一次定义
- `bus.rs`（app 侧）：每帧 `logic()` 首行 drain 全部事件 → `UiState::apply` 更新快照；命令经 `send` 统一出口
- 硬保障：CI 关卡 4 校验 core 依赖树零 egui/eframe（单向分层从约定升级为机器强制）

### 3.7 界面装配 — 星盘主仪 + 悬浮仪器坞 + 抽屉页（PL017 现役，PL023 盒模型定案）

- `window.rs`：`AppHandle`（logic：drain/探针/退出序列（Close 丢失自愈） + ui：首帧窗口几何夹取 → 首帧门控显示 → 悬浮仪器坞 → 页总装 → toast）；设置不再是浮窗，而是抽屉页；标题「天宫时计 · V{version}」（版本读 base.json）
- `pages/mod.rs`：总装配——页面区/底部坞显式分带；抽屉固定 350 宽，<760 全宽左扩（≥760 舞台 = 页宽 − 350，最小 410）；抽屉弹簧开合；ESC 关设置/回时钟；所有抽屉正文统一 `set_clip_rect(clip ∩ max_rect)`，超出抽屉内容区即裁掉（Foreground 弹层/背光/tooltip 另属独立层）
- `clock.rs`：单环 12h 四针表盘（60 刻度 + 12/3/6/9 内侧；时/分/秒走现实，黄针走加速 12h；AM/PM 胶囊当前半日文字金色、填充仍橙红/淡蓝；金圈=加速日进度色谱，2–10×scale，跨日 1s 平滑）；盘内以 320 为母版严格等比（scale = dial_d / 320；指针固定 60/90/110/100；刻度/字号/线宽/光晕/尾长全乘 scale；胶囊固定）；盘下 readout 铺满页面宽、竖线居中；整数 1–365 倍率条 + 量化行（365 档显示 1 年）；页头盒子模型（高 560 + 右栏实测宽决定行数；日期盒与右栏实测宽决定完整/精简；日期盒（CJK label）15.5 与农历块（11.5×2 + 3 = 26.0）按盒中线对齐）；星盘盒边长 = min(剩余高, 页宽 − 2×82)，下限 120、无上限；82 = 内容边→药丸 10 + 药丸 52 + 药丸→盘盒 20；可见盘 = 盒 − 20
- 抽屉页统一盒模型（PL021/PL023）：页头 20 + 标题盒 27.5 + 10 = 57.5；内容上边距 10；区域用 `BoxStack` 固定盒高 + 10 间距；盒高与基线按 `ui.json font_profile` 查表：`trim_grids = size / grid − cjk_ink_grids`，`h_cjk = size − step × trim_grids`（`step = grid − top_ratio − bottom_ratio`），`top = top_ratio × trim_grids`，`bottom = bottom_ratio × trim_grids`，`B = 盒底 − bottom`，`P = B − dy`；默认盒底对盒底，混排不拿基线做外部对齐；盒子位置不由字墨反推；滚动行用 `next` 登记整行高度
- 字体组合参数表（PL023.36–44）：`font_profile` 按“中文字体 + 数字字体”索引，每档存 `size / cjk_ink_grids / latin_ink_grids / digit_ink_grids / dy_cjk_grids / dy_latin_grids / dy_digit_grids / trim_grids`；三个写死常量 `grid 0.8 / top_ratio 0.2 / bottom_ratio 0.1`，四个实测值 `m_cjk`（中文上缘 + 下探）、`m_latin`（`a–z A–Z` 剔除 `g/j/p/q/y` 后的最大墨迹）、`m_digit`（`0–9` 最大墨迹）、`dy`（中文基线下最大下探）；`trim_grids = size / grid − cjk_ink_grids`，`h_cjk = size − (grid − top_ratio − bottom_ratio) × trim_grids`，`step = grid − top_ratio − bottom_ratio`；英文/数字按各自最大墨迹 `m_latin / m_digit` 走 `raw = m + 0.2 + 0.1`、`h = ceil(raw / step) × step`，`pad = h − raw` 按 0.1 单位分配（0.1 补下、0.2/0.4 均分、0.3 上 0.1 下 0.2），`bottom_latin / bottom_digit` 随之下移；英文/数字/混排 `dy = 0`，中文保留 `dy_cjk`，基线 = 盒底 − bottom；读数 10 档独立建档（hero 56/48/44/40/36，real 36/32/28/28/24），横向按表内档位跌落（≤基准、≥24，取最大可装档），不连续缩放；换字体只换表，不改公式；仅换数字字形且 `latin_ink` 仍由 MiSans 决定、`digit_ink` 仍按同一 `0–9` 口径、最大 advance 差 <0.5% 时可保留原表（PL026 Barlow Medium 已登记）；测量用 `ACCELWORLD_TEXT_MATRIX=1`，`t96` 为上缘、`a96` 为下探
- 倒计时：E2 hero 与 E7 近期节日固定为页头，不参与滚动；只有 E9 目标卡列表独立滚动（卡片右缘 +8px 的 4px 金色浮钮 + 上下 16px 渐隐 + 滚动时呼吸的小三角），列表视口高不足一张卡 50.0 时整块隐藏；E9 目标卡 50.0（10 + 15.5 + 5 + 9.5 + 10）；E15 页脚 101.5（标签 11.5 + 5 + 输入 19.5 + 10 + 按钮 35.5 + 20）；空态两行盒 15.5 + 5 + 11.5 整体居中，最小 52.0；目标时刻支持 `YYYY` / `YYYY-M` / `YYYY-M-D` / `M-D` / 完整时分，回车与添加等价
- 设置：无 ScrollArea；主题单行、减少动效/代理开关、代理字段、关于标题 20/600 + 10 + 2px 横线 + 10、版本/数据来源/字体三行 10；行高取最高盒、盒中线对齐；组内 10、组间 20；数据来源 `Open-Meteo`（无图标），字体 `MiSans / Barlow Medium (OFL)`；尾签右对齐、距抽屉内容底 20；高度不足按关于标题→字体→数据来源→尾签间隔 20→10 逐档跌落，版本/横线/尾签不撤；删关于后横线顶部按物理相位修正，无 0.5 token
- `theme.rs`：ui.json `colors.*` 深色实心单板（仅深色定案）→ egui Visuals + 语义色（strong/body/muted/meta/success 五层，对比度全矩阵 ≥4.5:1 实测）/input_border/border_strong/字号/间距/圆角访问器；MiSans Regular/Medium/Semibold 三档字重 + Barlow Medium 数字族（内嵌）+ Tabler 图标族；选中底 `selection` #2A3552 + `ink.strong` 文字
- `widgets/`：digits（等宽数字位）/ icons（Tabler 子集字体绘制）/ dock（悬浮带标签）/ page_header / field（show_fixed）/ switch / empty / rate_strip / slider（仅倍率映射）/ toast / primary_button / text_fit / motion / box_stack / scroll_kit（列表浮杆/渐隐/三角）
- 高 DPI 纪律：面/文本坐标一律逻辑点；标题栏底色经 DWMWA_CAPTION_COLOR 恒钉深色；默认 960×720、最小 560×420、无上限；启动任一方向超屏 → 560×420；位置夹进可见区
- 走查门：`ACCELWORLD_UI_SHOT` 截图探针（真窗逐页 PrintWindow PNG，`PW_CLIENTONLY` 已消除底部白带；固定 `ACCELWORLD_UI_SHOT_GEOMETRY` 测试几何）+ 用户桌面终审
- 历史：玻璃渲染（WGSL + GlassScene + Acrylic）废弃（UIR）；UIR 初代灰石板金调（UIR2 子夜星图换装）；UIR2 侧栏五页模型（UIR4 改星盘主仪+仪器坞+抽屉）；PL017 结构重排（图标坞/盘下读数/抽屉三段式/字重/短倍率条）；PL019 图标字体/自适应分栏/自绘 Select/反馈动效；PL021 五页盒模型/倒计时输入与错误内联/滚动登记修复；PL023 文字盒统一（默认零 bbox）/五页盒子对齐/原生控件进盒

### 3.8 日志 — 本地日期滚动 + 崩溃栈

- `tracing_subscriber` + `LocalDailyWriter`（`chrono::Local` 日期切文件，`accel-.log.YYYY-MM-DD`；对齐 Python 每日独立文件）
- 时间戳 `ChronoLocal`，带本地偏移（如 `+08:00`）；不用 tracing-appender 的 UTC daily
- panic hook → `.logs/crash-YYYY-MM-DD.log`（含本地时间 + location + backtrace）
- 级别读 base.json `log_level` token；后台任务 spawn 统一 join 监控（panic 记 error 不静默）
- 日志目录：exe 同目录 `.logs/`（绿色版解压目录；`cargo run` 落 `rs/target/<profile>/.logs/`）；配置 `config/user_config.json`、城市缓存 `world_cache.sqlite` 同基准
- release 构建使用 Windows GUI 子系统（`windows_subsystem = "windows"`），双击无控制台；debug 仍保留控制台便于探针

### 3.9 世界时钟 — hero + 滚动组件 + 城市搜索缓存

- 布局同倒计时：固定 hero（城市名 + 大号 24h 时间；日期周几 + `+8 时区` 偏移）→ `widgets/list_scroll` 可滚动列表 → 固定底部搜索；`footer_bottom = 20`。
- 滚动套件与倒计时共用：`ListScrollState` + `show(id_salt, probe_tag, …)`；渐隐/金色三角/4px 浮钮/拖拽统一。
- hero 城市不进入列表；行常显 pin（删除左侧），hover 只变色，点击替换 hero；hero 不能直接删，先 pin 新城市。
- 291 城 SQLite 主表（预置 db；12 中国 + 279 境外；中文/英文/拼音/首字母，不跑 geocoding）；国内表外城市走 Open-Meteo geocoding（英文名用拼音），境外只用本地表；多结果用户选择；结果/自定义城市落 `world_cache.sqlite`（rusqlite bundled），再次搜索命中缓存；候选第一行 `中文名 + 10px + 英文名 + 右对齐 [昨天/今天/明天 + 5px + 当地时间]`，第一/第二行盒间距 10px；第二行 `大陆 · 国家 · admin1 · 时区 · N 万`，大陆由 `continents.json`（ISO2）映射。geocoding 候选仅保留 `PPL*` 居民点且人口 ≥5 万，机场/县级乡级驻地/小地方不出现；内置 291 城为 curated 表，含极端时区小地区例外。
- `SetBaseTimezone` / `base_timezone` / `last_timezone` / `default_timezone` 已退役； persisted `world_hero_city`（城市名）。

### 3.10 多语言 — JSON 词条 + 编译期 Keys + 三态语言模式

- 词条：`rs/config/static/i18n/zh-CN.json` / `en-US.json`，扁平点分 key；`include_str!` 编译期嵌入，`OnceLock` 惰性解析。
- `accel-core/build.rs` 读取 `zh-CN.json` 生成 `Keys` 枚举；原始文本扫描重复 key，并校验中英 key 集合一致；缺失即 `cargo build` 失败。
- `accel_core::i18n::t(Keys)` 按进程级当前语言查表；缺 key 回退 zh-CN，仍缺返回 key + warn；`fill` 处理 `{name}` 占位符。
- 语言：`LanguageMode`（System / ZhCn / EnUs，存 `system` / `zh-CN` / `en-US`）+ 解析后的 `Language`；`UserConfig.language` 空/非法按 System。`platform/locale.rs` 读 Windows `GetUserDefaultUILanguage`（`zh-*` → zh-CN，其他 → en-US）；System 每次启动跟随系统，中文/英文永久固定。
- 切换：设置页语言行三按钮（系统/中文/英文；英文 SYS/CN/EN）发 `FrontendCommand::SetLanguage(mode)`；后端落盘后回 `LanguageChanged { mode, language, saved }`；`window::sync_language` 更新全局语言、窗口标题与托盘菜单。
- 公共节日：`holidays_en.json` 短英文名（New Year / Spring / Lantern / …）；节气、初几、月相、财神方向仍回退中文。
- 错误：`BackendEvent` 只带 `ErrorCode`，UI 查短句；原始错误只写日志。英文标签沿用 CJK 文字盒，布局几何不变。

## 4. 代码风格观察

| 方面     | 实际情况                                                                          |
| -------- | --------------------------------------------------------------------------------- |
| 命名风格 | 函数/变量/字段 `snake_case`，类型/trait/枚举 `CamelCase`，常量 `UPPER_SNAKE_CASE` |
| 注释语言 | 中文；`///` 文档注释（1-3 行）+ `//!` 模块头 + 文件末 `// ===== 说明区`           |
| 错误处理 | 库层 `Result<T, E>` + `thiserror`；构建/初始化期 panic 快速失败（中文文案）       |
| 类型     | 公开 API 显式签名；`Option`/`Result` 表达空值与失败                               |
| import   | 三段顺序（标准库 → 第三方 → 本地），顶层 import                                   |
| 配置格式 | JSON；静态 `config/static/*.json`（include_str 嵌入）+ 用户配置 serde 反序列化    |
| 路径处理 | 强制 `std::path::Path`/`PathBuf`                                                  |
| 格式化   | `cargo fmt`（4 空格、行宽 100）；`cargo clippy -D warnings` 零警告                |
| 测试     | core 内联 `#[cfg(test)]` 就近单测 + app 单测就近放置                              |
| 临时文件 | `.temp/`（gitignore）                                                             |

## 5. 与 DeepTransHub 对比

| 维度       | AccelWorld RS                                            | DeepTransHub                              |
| ---------- | -------------------------------------------------------- | ----------------------------------------- |
| 应用形态   | Rust GUI（egui + eframe/glow）                           | CLI 菜单 + subprocess 调度脚本            |
| 配置管理   | `config/static/` 静态层 + serde 用户配置                 | `config/static/` 静态层 + key.json        |
| 配置加载   | `Static::get()` 单例（include_str + OnceLock）           | `get_static_config()` 单例                |
| 上下文聚合 | `TimeInfo`/`LunarInfo`/`WeatherData`/`UserConfig` 四 DTO | `_XxxContext` 四工具各自 dataclass        |
| 重试       | `util/retry.rs` 泛型 `retry()` + `IsRetryable`           | `utils/error_handler.py` `retry_call()`   |
| 并发模型   | tokio 后台 runtime + mpsc 命令/事件总线                  | 串行 + Ctrl+Q 文件信号优雅退出            |
| 数据存储   | JSON 用户配置 + data/ 静态数据表                         | Excel 状态机 + SQLite 词汇库              |
| 日志系统   | tracing 本地日期滚动 + 本地时间戳 + panic hook 崩溃栈    | 按天+序号 usage 日志 + 分析工具链         |
| 代码规范   | AGENTS.md 成文（`///`+`//!`+说明区房规）                 | AGENTS.md 成文（同源，DeepTransHub 更早） |
| 工作流体系 | 2026-09-10 接入（本文档交接）                            | w/x/y/z 四件套 + skills + 审计流程        |

- 镜像映射表（Python → Rust）见 `z.plan.md`「总纲修订一」；执行偏移与豁免清单见 z.plan 各 PL 完成记录节
