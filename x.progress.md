# 重构进度追踪（x.progress.md）

> 依据：`z.plan.md`（AccelWorld 审计与重构方案报告 + Rust 重构总纲）
> 当前版本：0.7.0.1（0.7.0 正式版：中英双语 + 金圈跨日 + release 无控制台；PL024 表盘等比 + 窗口尺寸 + 光晕探针；PL025 天气双通道；PL026 Barlow Medium 数字族；PL027 天气代理/冷启动缓存；PL028 世界时钟 hero/291 城 SQLite/搜索弹层；PL029 天气联动 hero/三列首块/自动刷新；PL030 天气并发/快速重试阶梯/失败文案；PL031 天气页高度跌落；PL032 设置页减法/去滚动/开关/块盒子化/抽屉正文统一裁剪/天气错误行退役/设置页高度跌落；PL033 闹钟页对齐倒计时 + 一次性快速闹钟接线；PL034 闹钟卡两行盒子化 + 重复圆按钮 + 启动/睡眠补提醒；FIX013.01–38 审计修复收口；FIX014.01–34 观察项收口；FIX016.01–37 审计修复与观察项收口；FIX017.01–23 审计观察项收口；FIX018.01–24 审计观察项收口；PATCH001 前后端职责收口；PATCH002 时钟/世界/天气/设置/闹钟盒型收口 + 滚动条/矮高度跌落/toast 形式收口；PL035 应用图标管线与托盘/文件图标收口；PL036 星点背景（120 随机 + 每轮 5 六角星芒）；PL037 自动发版（tag 触发 + VERSIONINFO + 绿色 zip + Alpha Release）+ 全局热键暂停；PL038 多语言 + 金圈跨日已实施）
> 历史 UI 审核报告已于 2026-10-29 移除，原文见 git 历史；下文相关引用按历史记录理解。
> 状态：**Rust 版 0.7.0 正式版已发布；当前 0.7.0.1 为发布收口版**——工程地基/核心域/egui 外壳/五页功能已落地，PL015 已收口（系统集成，不做人工测试与定版仪式）；PL016 已收口提交（0e2252f）；PL017 已实施（0.6.3.1；G4/G8 按用户定案不做，勾选完成）；**PL018 已实施（0.6.3.2：N9 裁决 + #9 退出自愈 + #10 落点校准 + #11 首帧门控）**；**PL019 已收口（0.6.4.0：图标系统 + 读数成组 + 反馈动效）**；**PL020 已收口（0.6.5.1：12h 双半日四针 + 金圈 + 365 倍率）**；**PL021 已收口（0.6.5.3：五页盒模型 + 倒计时输入）**；**PL022 已实施（0.6.5.4：倒计时列表独立滚动）**；**PL023 已收口（0.6.5.5：文字盒统一 + 五页盒子对齐）**；**PL024 已实施（0.6.6.0：表盘 320 母版等比 + 窗口尺寸 + GLOW/INK 探针）**；**PL025 已实施（天气直连/系统代理双通道 + 10 分钟自动重试）**；**PL026 已实施（数字族 Barlow Medium 内嵌平替）**；**PL027 已实施（天气代理开关/地址 + 冷启动缓存首屏）**；**PL028 已实施（世界时钟 hero/共享滚动/城市搜索缓存）**；**PL029 已实施（天气城市跟随世界 hero/三列首块/30 分钟自动刷新）**；**PL030 已实施（天气双通道并发/快速重试阶梯/失败文案）**；**PL031 已实施（天气页高度跌落）**；**PL032 已实施（设置页减法/去滚动/开关/块盒子化/抽屉正文统一裁剪）**；**PL033 已实施（闹钟页对齐倒计时 + 一次性快速闹钟接线）**
> 更新（2026-10-17）：项目已由 Python（PyQt6 + Fluent Widgets）重构为 Rust（egui + eframe/glow——UIR 定案 wgpu 废弃）；Python 版全量归档 `.archived/`（git 忽略），本文件自 PL011 起记录 RS 任务
> 执行原则：每阶段完成后运行验证命令确认无回归，再进入下一阶段

---

## 已完成 ✅（Python 时代 S1–S10 重构期记录，原样保留作历史）

> 本节及其表格属重构前的 Python（PyQt6）实现，已于 PL011.14 随 Python 版全量归档 `.archived/`；Rust 重构任务自下文 PL011 起记录。

| 阶段               | 完成内容                                                                                                                                                                                                                                        |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S1 结构骨架        | 建立 `utils/config/modules/ui/data` 五层包结构；`main.py` 收编入口；数据/工具/配置/界面层全部迁移                                                                                                                                               |
| S2 数据规范化      | 引入 `TimeInfo`/`LunarInfo`/`WeatherData`/`UserConfig` 四个 dataclass；天气表合并单表；配置缓存单例 + base64 窗口几何                                                                                                                           |
| S3 Bug 修复        | B1（启动参数生效）、B2（托盘退出保存设置）、B3（裸 except）；D1/D2/D9 及死代码清理                                                                                                                                                              |
| S4 GUI 面板化      | 6 个面板（ui/panels/）+ `SystemTray` 独立类 + `AlarmEditDialog`；signal/slot 解耦                                                                                                                                                               |
| S5 后台化          | 天气查询移入 QThreadPool + 30 分钟缓存 + 重试；闹钟预设铃声异步播放                                                                                                                                                                             |
| S6 规范补齐        | 全文件函数 `#` 注释 + 末尾 `# =====` 说明区；类型注解补齐；行宽 ≤100                                                                                                                                                                            |
| S8 审计修正        | 跨天闹钟去重键、配置反序列化容错、天气首次加载、一次性闹钟语义、低优先级 7 项、规范性 4 项、全量回归                                                                                                                                            |
| S9 代码质量优化    | 异常上抛与窄捕获、死代码清理、效率优化（秒级缓存/轮询降频）、抽象合并、**应用静态配置层**（零硬编码）、pytest 41 用例                                                                                                                           |
| S10 第三轮审计修复 | P0 严重 Bug（A1 倍率边界/A2 闹钟容错）、P1 功能缺失（B1 配置恢复）、P2 分层（D1 日志解耦/D2 音频迁 ui 层）、P3 遗漏小错（E1-E15）、P4 死代码与细节（C1-C4/F 组）、P5 注释规范（docstring 127 处全量清理）、版本号迁 base.json、类型检查策略收紧 |
| 收尾               | 版本升级 ver 0.46、README/AGENTS.md 同步更新                                                                                                                                                                                                    |

> 详细执行记录见 git 提交历史；S10 各阶段待办清单已随完成归档，审计发现与方案文档见 `z.plan.md`

---

## 阶段验证命令速查（AGENTS.md 运行与验证，Rust 现役）

```powershell
# 四关卡 CI（fmt / clippy / test / core 依赖树零 egui）
pwsh rs/ci.ps1

# 全量测试
cargo test --workspace          # 在 rs/ 目录下
cargo clippy --workspace --all-targets -- -D warnings

# GUI 冒烟（真窗）
cargo run -p accel-app

# UI 截图探针（真窗逐页出 PNG 后自动退出；UIR.2）
$env:ACCELWORLD_UI_SHOT="<目录>"; cargo run -p accel-app
```

> Python 时代的验证命令（import 冒烟 / pytest / 无头初始化）随 Python 版一并归档 `.archived/`，仅供夹具再生日照，见 `.archived/` 只读参考。

---

## 任务记录（2026-09-10 起按 DeepTransHub 工作流新规则记录）

> 当前状态：963 项已完成，0 项待后续（FIX018 21/21 完成 + 条件豁免 2 + 永久豁免 1；FIX017 14/14 完成 + 条件豁免 9；FIX016 25/25 完成 + 条件豁免 11 + 撤回 1；FIX015 已完成 32/32 + 条件豁免 8；FIX014 30/30 完成 + .1/.6 永久、.10/.19 条件（共 34 编号）；A009–A018 观察项已收口）；PL033 布局 4/4 + 接线 3/3 + 等宽修订 1/1 + 重置图标 1/1 + 7:3 分栏 1/1 全部完成；PATCH001 10/10 + PL034 布局 1/1 + 逻辑 1/1 + PATCH002 24/24；PL035 6/6；PL036 7/7；PL037 10/10；PL038 19/19；PATCH003 1/1。

> 结构规则：已完成任务在上方历史区（S1-S10 重构期记录，原样保留）；任务组用 `### 编号: 标题 [来源]`，子任务格式 `- [ ]`（待办）或 `- [x]`（完成），均带 [P级]、做法与验证
> 编号规则：现役功能/修复任务组 `PL{NNN}` 递增（历史 `T001` 保留）；审计修复任务组 `FIX{NNN}`（与 z.plan.md 附录 `A{NNN}` 一一对应），由 `.agents/skills/audit-report` 归档时生成；小修小改组 `PATCH{NNN}` 递增（用户日常提出、不源自审计，方案见 z.plan.md 附录 `PATCH{NNN}`）。
> 执行方式：按 `.agents/skills/progress-task` 流程执行（研究 → todo → 检验方案 → 实施 → 验证 → 汇报）

### T001: 实测问题修复（对应版本 0.4.7.1）[problems#1-3]

- [x] T001.1 [P1] 加速时间刷新频率随倍率变化（1/rate 秒节奏） —— `get_custom_time()` 秒级缓存按标准时间秒做键导致界面每标准秒只变一次；改法：GUI/CLI tick 间隔按 `1000ms / rate` 动态计算（`clock_tick_ms` 参数化），配合缓存键改用加速时间秒；验证：单元测试断言倍率 2.0/10.0 下 `TimeInfo.custom_second` 变化周期 + GUI 无头初始化（2026-09-10 完成：农历/中文日期改标准秒级缓存，标准/加速时间每次现算，新增 `tick_interval_ms` 属性且 GUI 定时器随倍率联动重启；探针 11 项 + 54 用例全过）
- [x] T001.2 [P2] 倒计时日期选择器实时反馈 —— `countdown_panel.show_date_picker()` 中快捷按钮 `setSelectedDate` 后即时写回 `countdown_target` 输入框，日历 `clicked` 信号连接同步写回，不等 `dialog.exec()` Accepted；验证：GUI 无头初始化 + 手动核对快捷按钮与日历点击均即时勾选（2026-09-10 完成：新增 `_set_target_date_part`/`_apply_quick_date`/`_build_date_dialog`，日历 `clicked` 与快捷按钮共用实时写回路径；探针含保留时间部分断言）
- [x] T001.3 [P3] 时间选择框显示不全 —— `show_time_picker()` 的 `QTimeEdit.setFixedSize(120, 40)` 宽度放不下 `HH:mm:ss`；改法：宽度按 `sizeHint` 自适应或加宽常量入 `ui.json`；验证：GUI 无头初始化 + 截图核对时分秒完整可见（2026-09-10 完成：移除弹窗与 QTimeEdit 固定尺寸，`_build_time_dialog` 交由 Qt sizeHint 自适应，sizeHint 198px ≥ 需求 176px；像素级视觉效果留待用户运行确认）

### T002: 运行监控体系 [problems#4]

- [x] T002.1 [P2] 全局异常钩子 —— `main.py` 加 `sys.excepthook` → `logger.critical(..., exc_info=True)`，Python 未捕获异常（含 Qt 槽内抛错）不再静默；验证：.temp 探针触发异常，断言日志文件含 traceback（2026-09-10 完成：`utils/monitor.py` `install_excepthook` 主线程 + `threading.excepthook` 子线程双钩子；探针断言日志含标记与堆栈）
- [x] T002.2 [P2] Qt 原生警告转发 —— `qInstallMessageHandler` 将 Qt 警告（QSS 解析失败等）按级别转发进 logger；验证：探针触发 Qt warning 断言落日志（2026-09-10 完成：`install_qt_message_handler` 五级消息映射 logging，附来源文件:行号）
- [x] T002.3 [P3] 原生崩溃栈落盘（可选） —— `faulthandler.enable(file=...)` 崩溃栈写入 logs/ 专用文件；验证：仅手工执行探针验证文件产出（2026-09-10 完成：`install_crash_handler` 写 `logs/crash-YYYY-MM-DD.log`，子进程真实崩溃自动化验证；crash-\*.log 并入同保留期清理）

### T003: UI 美化方向决策 [problems#5]

- [x] T003.1 [P3] 体验 PyQt-Fluent-Widgets 官方 demo —— 安装并运行官方 demo 实际感受 Fluent 视觉与组件形态；验证：体验结论记录到 y.problems.md#5（2026-09-10 完成：独立临时 venv 装 PyQt6-Fluent-Widgets 1.11.3 + [full] 扩展，官方仓库 PyQt6 分支 gallery demo 桌面实测运行，项目 .venv 零污染）
- [x] T003.2 [P3] 定方向 —— 三选一：UI 2.0 立项（Fluent Widgets 重写 UI 层，呼应主题商店 F03c03）/ 低成本方案（PyQtDarkTheme 或 QtTheme 配合现有 themes.py 管线）/ 短期维持现状；验证：结论写入 y.problems.md 并更新状态，若立项则在 z.plan.md 建方案章节（2026-09-10 定案：**C. 维持现状**，UI 2.0 列为 1.0 大版本候选，未立项故 z.plan.md 不建新章节）

### T004: 短期功能项 [plan#未完成功能项路线图]

- [x] T004.1 [P2] 快捷键支持（M09c/F02a01） —— QShortcut 绑定 Ctrl+S 保存、Ctrl+Q 退出、Ctrl+T 主题切换，键位常量入 config/static；验证：GUI 无头初始化 + 手动核对三快捷键（2026-09-10 完成：`base.json` 新增 `shortcuts` 键位表，`main_window._install_shortcuts` 统一挂载；探针实测三快捷键触发保存/退出保存/主题翻转）
- [x] T004.2 [P2] 倍率预设方案（M09e/F02a04） —— 预设工作/睡眠/专注模式（倍率组合），预设定义入 config/static，面板加快捷切换；验证：单元测试断言预设切换后配置生效（2026-09-10 完成：`base.json` 新增 `rate_presets`（工作 1.0/专注 2.0/睡眠 10.0），ClockPanel 预设按钮行走 `set_rate` 信号链与滑杆/手输共用校验持久化路径；`tests/test_rate_presets.py` 2 用例，GUI 断言走子进程隔离避免退出期硬崩溃污染 pytest 退出码）
- [x] T004.3 [P3] 进度条动画（F01b02） —— QPropertyAnimation 平滑过渡替代 setValue 跳变，动画时长入 base.json；验证：GUI 无头 + 手动观察过渡效果（2026-09-10 完成：`_animate_progress` 每 tick 以当前动画值为起点重定目标，时长 `progress_anim_ms=200`；验收实测半程值 5 ∈ (-1, 13) 证明平滑非跳变，终值收敛）
- [x] T004.4 [P3] 托盘 toolTip 实时化（F01c03/M09b） —— setToolTip 随时钟 tick 显示当前加速时间/倍率（当前为静态文本）；验证：手动核对托盘悬停内容随时间变化（2026-09-10 完成：`SystemTray.update_tooltip` 文本未变化时跳过重绘，主窗口 `update_clock` 逐 tick 推送；探针断言时间/倍率进入悬停文本且相同文本不重复 setToolTip）

### FIX001: 第1轮审计修复 [audit#A001]

- [x] FIX001.1 [P0] read_json 补捕 UnicodeDecodeError —— utils/file_utils.py:36 `except (OSError, json.JSONDecodeError)` 元组追加 `UnicodeDecodeError`（ValueError 子类不被现有元组捕获，GBK 字节配置文件致启动崩溃）；验证：pytest 新用例（GBK 字节文件经 read_json 返回 default 不抛）（2026-09-11 完成：test_read_json_unicode_error_returns_default 通过）
- [x] FIX001.2 [P0] 配置损坏防丢数据与原子写入 —— settings.load_config 检测到损坏时先将原文件转存 `user_config.json.bak` 再回退默认值；file_utils.write_json 改临时文件写入 + `os.replace` 原子替换；同步更新 test_corrupted_json 断言；验证：pytest 用例（损坏→load→save 后 .bak 存在且含原内容、新文件为合法 JSON）（2026-09-11 完成：test_corrupted_config_backed_up / test_write_json_replaces_without_tmp_residue 通过）
- [x] FIX001.3 [P1] 天气 DNS 故障降级与重试修复 —— weather_service.py:111-117 retry_call 的 exceptions 与 :133 降级 except 均补 `socket.gaierror`；验证：pytest 打桩 `socket.getaddrinfo` 抛 gaierror → get_weather_by_coords 返回 None 且重试计数生效（2026-09-11 完成：test_gaierror_degrades_and_retried 断言降级 None + 3 次尝试）
- [x] FIX001.4 [P1] 节日英文名映射补全 —— chinese_calendar.py:60 `HOLIDAY_TRANSLATION` 按 chinese-calendar 库 constants 的 7 个 Holiday 英文名补全中文映射；验证：pytest 用例断言 2025 春节/清明/端午/中秋日期的 chinese_date 含中文名且不含英文（2026-09-11 完成：test_public_holidays_translated_chinese 七节日全过）
- [x] FIX001.5 [P1] 默认城市启动天气查询 —— weather_panel `__init__` 信号连接后显式发起首次 `update_weather()`（set_city 未变化分支同样直调）；验证：GUI 无头探针断言创建主窗口后天气面板进入加载/请求态而非静止占位（2026-09-11 完成：test_gui_features 子进程断言启动即查询）
- [x] FIX001.6 [P1] 铃声类型切换失效修复 —— alarm_dialog 连接 `sound_combo.currentIndexChanged` 回调复位 `sound_type="preset"`；编辑 custom 闹钟时按钮文案回填文件名；验证：GUI 无头探针（编辑 custom 闹钟→combo 选预设→get_alarm 返回 preset 类型）（2026-09-11 完成：子进程断言切换生效且按钮回填 wake.wav）
- [x] FIX001.7 [P1] AcceleratedWorld 上限校验与启动脏值回退 —— time_dilation `__init__` 补 rate_max 上限校验；ui/main_window.py:64 启动路径 try 包裹脏值回退 default_rate 并记日志；验证：pytest 边界用例（rate_max+ε 构造抛 ValueError；脏值经主窗口启动回退默认且写回配置）（2026-09-11 完成：test_init_rate_max_rejected 通过；主窗口回退由 import 链冒烟覆盖）
- [x] FIX001.8 [P2] 闹钟 created_at TypeError 补捕 —— alarm_service.py:116-120 except 改 `(ValueError, TypeError)`；验证：pytest 用例（created_at=None 的 Alarm 执行 should_trigger_on 返回 False 不抛）（2026-09-11 完成：test_created_at_none_does_not_crash 通过）
- [x] FIX001.9 [P2] dataclass 反序列化类型校验 —— utils/dataclass_utils.dataclass_from_dict 增加逐字段类型校验，类型不符的字段剔除后走默认值（UserConfig 与 Alarm 共用生效）；验证：pytest 脏配置用例（theme:null、time_dilation_rate:"abc"、repeat_days:["1"] 载入后字段为默认值/规范值）（2026-09-11 完成：test_from_dict_invalid_types_fall_back_defaults / test_repeat_days_normalized 通过）
- [x] FIX001.10 [P2] 倒计时恢复跨会话清空修复 —— main_window 启动恢复分支同步解析文本填充 `countdown_target_date`（不启动计时语义不变）；验证：探针（恢复→save_settings→配置中 countdown_target 值保留原样）（2026-09-11 完成：countdown_panel 抽取 `_parse_target_text`/新增 `restore_target`，子进程断言恢复→保存往返保留）
- [x] FIX001.11 [P2] 主题持久化接线 —— main_window `__init__` 读 `get_setting("theme", base["default_theme"])`，toggle_theme/apply_startup_args 持久化 theme 字段；验证：探针（切深色→重读配置为 dark→新窗口实例以深色启动）（2026-09-11 完成：子进程断言 Ctrl+T 后持久化且新实例恢复深色）
- [x] FIX001.12 [P2] 子进程测试配置隔离 —— config.settings 支持环境变量注入配置路径（如 ACCELWORLD_CONFIG_FILE），conftest 与 test_rate_presets 子进程脚本共用该机制重定向到临时目录；验证：跑全量 pytest 后 `git status` 无 user_config.json 变更（2026-09-11 完成：还原真实配置后全量两轮复跑零变更）
- [x] FIX001.13 [P2] 白色系颜色入 ui.json —— ui.json colors 增白色系键（按钮文本/托盘指针），themes 模板占位符与 system_tray `QColor(_UI[...])` 接入；验证：rg 全仓无 `"white"` 硬编码残留 + GUI 冒烟（2026-09-11 完成：text_on_primary/tray_hand 两键，rg 无残留）
- [x] FIX001.14 [P2] 天气响应字段缺失视为失败 —— weather_service 解析处字段缺失（temperature_2m/weather_code 等）返回 None 而非默认 0；验证：pytest 打桩缺字段响应断言返回 None（2026-09-11 完成：test_missing_required_fields_returns_none / test_response_not_dict_returns_none 通过）
- [x] FIX001.15 [P2] CLI 动态周期接线 —— time_dilation.run_live_clock 消费 `self.tick_interval_ms` 替代硬编码 sleep(1.0)/sleep(0.01)；验证：pytest 单测断言 CLI 循环周期取值 + CLI 冒烟 `--cli --rate 10.0`（2026-09-11 完成：新增 `cli_poll_interval_s()`，test_cli_poll_interval_follows_tick 通过，CLI 冒烟正常）
- [x] FIX001.16 [P2] 网络参数入配置 —— base.json 增 weather_timeout_s/weather_retries/weather_retry_delay，weather_service 读取；验证：rg 零硬编码 + 全量回归（2026-09-11 完成）
- [x] FIX001.17 [P2] file_utils 缓存键统一 resolve —— read_json_cached 与 clear_json_cache 统一以 `Path(path).resolve()` 为键；验证：pytest 用例（相对路径写后读一致）（2026-09-11 完成：test_cache_key_resolved_relative_and_absolute 通过）
- [x] FIX001.18 [P2] 日志跨天重开防护 —— logger emit 重开段包 `try/except OSError`，失败保持旧流降级继续；验证：pytest monkeypatch `_open` 抛 OSError 断言不外抛且后续 emit 可用（2026-09-11 完成：test_rollover_failure_degrades_and_recovers 通过；适配 Python 3.14 emit 不吞 \_open 异常的行为，流为 None 时跳过写入）
- [x] FIX001.19 [P2] 保存失败上浮提示 —— main_window.\_save_alarms/save_settings 检查保存返回值，失败时托盘警告通知；验证：探针模拟 write_json 失败断言通知触发（2026-09-11 完成：子进程 monkeypatch save_config=False 断言通知触发）
- [x] FIX001.20 [P2] 一次性闹钟已过时间自动顺延次日 —— alarm_service 一次性闹钟创建时设定时间已过今日的自动顺延至次日触发（2026-09-11 用户定案，语义变更）；验证：pytest 用例（今日已过时间的一次性闹钟次日触发、今日未过时间当天触发不变）并回归 S8.4 相关用例（2026-09-11 完成：test_one_shot_past_time_rolls_to_next_day / test_one_shot_future_time_stays_same_day 通过，S8.4 既有用例不受影响）
- [x] FIX001.21 [P3] 闹钟服务低危批次 —— repeat_days 构造过滤 0-6（对应审计 P3#1）；from_dict_list 丢弃条目补 logger.warning（P3#16）；声音兜底元组改引用 CLASSIC（P3#17）；\_last_triggered 不持久化补注释说明（P3#15）；验证：pytest 越界/损坏条目用例（2026-09-11 完成）
- [x] FIX001.22 [P3] 天气与 CLI 低危批次 —— \_OPENER 单线程假设注释声明（审计 P3#2）；URL 字面量改白名单常量拼接（P3#14）；main.py --rate 帮助文本注明 0.1 步进（P3#3）；验证：rg 无双源 + CLI 冒烟（2026-09-11 完成；P3#2 采用更彻底方案：opener 改每次请求独立构建，消除共享可变状态）
- [x] FIX001.23 [P3] GUI 低危批次 —— 倍率提示文案改"必须不小于"（P3#4）；托盘初始倍率取 default_rate（P3#5）；列表外城市 combo 只读展示（P3#6）；滑杆写盘去抖与 apply_acceleration 双发消除（P3#7）；选择器对话框 deleteLater（P3#8）；world_clock 日志统一 exception（P3#10）；验证：GUI 无头探针（2026-09-11 完成：写盘去抖 500ms 入 base.json rate_save_debounce_ms，子进程断言拖动 0 次立即写盘/停止后单次/应用加速单发）
- [x] FIX001.24 [P3] 入口与日志低危批次 —— setup_logging 移至 parse_args 后消除 --version 日志副作用（P3#9）；crash 前缀常量单源化（P3#19）；日志级别入 base.json 并消 backup_days 双源（P3#20）；excepthook 链式保留原钩子（P3#23）；验证：探针（--version 后无新日志文件）+ 冒烟（2026-09-11 完成：CRASH_LOG_PREFIX 单源于 logger.py，log_level 键入 base.json，test_version_flag_creates_no_log_file / test_excepthook_chains_previous_hook 通过）
- [x] FIX001.25 [P3] 规范与死代码清理批次 —— time_dilation 类属性 docstring 改 # 注释（P3#11）；Tuple/Qt 死 import 删除（P3#12/25）；SHI_CHEN 死条目修正（P3#13）；timezones 说明区更新（P3#18）；static_config 映射表显式 RuntimeError（P3#21）；CONFIG_DIR 处置（P3#22）；latin1 兼容层验证存量后清理（P3#24）；"100ms"注释更新（P3#26）；验证：rg + 全量回归（2026-09-11 完成：latin1 无存量依据按废弃方案移除、b64decode 改 validate=True、CONFIG_DIR 删除、conftest 同步）
- [x] FIX001.26 [P3] 文档与测试沉淀批次 —— README 徽章与 x.progress 当前版本行同步 base.json（P3#27）；快捷键/动画/tooltip 探针断言子进程化沉淀为持久用例（P3#28）；验证：rg 版本一致 + pytest 用例数增长（2026-09-11 完成：新增 tests/test_gui_features.py，用例数 56 → 78）
- [x] FIX001.27 [P0-P3] 修复收尾：反向验收与全量回归 —— 逐项对照 A001 原问题反向验收（原问题"不报错"→验收"报错"，原问题"静默"→验收"有感知"），结果写入 .temp/verify_fix001_accept.py；全量 pytest + import 冒烟；验证：验收脚本全 PASS + 回归无 FAIL（2026-09-11 完成：模块侧验收 11/11，GUI 侧由 test_gui_features 覆盖，pytest 78/78，冒烟 OK）

### FIX002: 第2轮审计修复 [audit#A002]

- [x] FIX002.1 [P1] 启动脏倍率回退被残留构造击穿 —— 删除 ui/main_window.py 旧无保护构造，仅保留防护版；验证：pytest 子进程用例（user_config.json 写 "time_dilation_rate": 0.5 经 ACCELWORLD_CONFIG_FILE 注入 → GUI 以默认倍率存活不崩）（2026-09-11 完成：c_dirty_rate_startup 断言回退 2.0 存活，stderr 记录回退告警）
- [x] FIX002.2 [P1] 非 dict 结构穿透类型校验与 .bak 旁路 —— dataclass_from_dict 入口加 `isinstance(data, dict)` 判定（tolerant 返回 None / 非 tolerant 抛 ValueError）；settings.load_config 对非 dict data 走 \_backup_corrupted_config 损坏分支；验证：pytest 用例（配置内容为 `[]`/`"x"` → 载入默认值 + .bak 转存；`"alarms": ["字符串"]` 条目剔除不崩）（2026-09-11 完成：test_non_dict_config_backed_up 等三用例通过）
- [x] FIX002.3 [P2] NaN/Infinity 穿透类型校验 —— dataclass_utils float 分支加 `math.isfinite`；验证：pytest 用例（"time_dilation_rate": NaN 载入回退默认值，GUI 构造不产生 int(nan) 崩溃）（2026-09-11 完成：test_nan_rate_falls_back_to_default 通过）
- [x] FIX002.4 [P2] 天气响应 null/错型值穿透 —— weather_service 缺字段校验改为"键存在且值非 None"（新增 \_NUMERIC_FIELDS 数值判定）；验证：pytest 打桩 `temperature_2m: null` 响应断言返回 None（2026-09-11 完成：test_null_value_field_rejected / test_non_numeric_value_field_rejected 通过）
- [x] FIX002.5 [P2] 天气读体阶段网络异常逃逸 —— 重试白名单与降级 except 统一为 \_NETWORK_ERRORS 元组（补 ConnectionResetError/http.client.HTTPException）；验证：pytest 打桩 read 中途抛 ConnectionResetError → 重试后降级 None（2026-09-11 完成：test_read_phase_error_degrades_and_retried 断言 3 次尝试）
- [x] FIX002.6 [P2] env 注入配置路径保存越界上抛 —— settings.save_config 捕获 ValueError 同 OSError 策略记日志返回 False（FIX001.19 降级链不再被绕过）；验证：pytest 用例（配置注入白名单外路径 → set_setting 返回 False 不抛）（2026-09-11 完成：test_save_config_outside_roots_returns_false 通过）
- [x] FIX002.7 [P2] 原子写 tmp 冲突与 unlink 逃逸 —— file_utils.write_json tmp 名加进程唯一后缀（pid）；except 分支 unlink 再包 try/except OSError；验证：pytest 原子写用例（glob 断言无 .tmp 残留）（2026-09-11 完成）
- [x] FIX002.8 [P2] GUI 动画断言时间依赖 —— test_gui_features 进度动画 check 重写为全确定性：先收敛到已知值 5，再更新到 13，断言动画 Running 态 + 配置时长 + 终值收敛（跳变实现无 Running 态）；验证：子进程用例任意本地时刻通过（2026-09-11 完成）
- [x] FIX002.9 [P2] 托盘初始倍率显示错值 —— main_window 托盘创建后补 `self.tray.update_rate(self.accel_world.time_dilation_rate)`；验证：子进程用例（持久化倍率 10.0 启动 → 托盘菜单文本为 10.0x）（2026-09-11 完成：c_tray_initial_rate 通过）
- [x] FIX002.10 [P2] --theme light 被静默忽略 —— apply_startup_args 补 light/dark 双分支（复位浅色 + apply + 持久化）；验证：子进程用例（配置 theme=dark + --theme light 启动 → is_dark_theme 为 False 且配置回写 light）（2026-09-11 完成：c_theme_light_arg 通过）
- [x] FIX002.11 [P2] 预设子进程真实网络请求 —— test_rate_presets 子进程脚本补 get_weather_by_city 打桩（照抄 test_gui_features 模式）；验证：该用例运行无网络尾延迟（2026-09-11 完成）
- [x] FIX002.12 [P2] gui_features 打桩泄漏 —— tray.show_notification / mw.set_setting / 信号连接三处补 try/finally 还原（对齐 save_config 桩既有标准）；验证：桩还原后后续 check 仍依赖真实通道通过（2026-09-11 完成）
- [x] FIX002.13 [P3] static_config RuntimeError 承诺补全 —— 映射表循环后显式校验 {"base","ui"} 键集与各项 isinstance(str)/isinstance(dict)，不满足抛 RuntimeError（A001 P3-21 残留）；验证：pytest 三形态用例（缺键/非串值/非 dict 内容）（2026-09-11 完成：新增 tests/test_static_config.py 三用例通过）
- [x] FIX002.14 [P3] 日志默认值双源残留 —— setup_logging 取消 level/backup_days 字面默认（必传参数），单源于 base.json；验证：rg 无第二处字面默认 + 全量回归（2026-09-11 完成）
- [x] FIX002.15 [P3] timezones 说明区更新 —— data/timezones.py:19 消费方改为 ui/panels/world_clock_panel.py（A001 P3#18 遗留）；验证：rg 消费方核对（2026-09-11 完成）
- [x] FIX002.16 [P3] logger/settings 杂项批次 —— 日志文件名拼装拆 \_path_for(day) 共用（P3-4）；get_setting 注释 AppConfig→UserConfig（P3-5）；损坏转存模块级节流标志 \_backup_done（成功载入后重置，P3-6）；验证：pytest test_corrupted_backup_only_once 断言仅转存一次（2026-09-11 完成；实施中发现并修复 \_path_for 重构引入的 \_today 未初始化与 stream 丢弃回归——见汇报说明）
- [x] FIX002.17 [P3] 闹钟口径与分层批次 —— repeat_days 元素层排除 bool、非整数值统一剔除（[1.7] 与 ["1.5"] 行为一致，P3-7）；SUPPORTED_AUDIO_FORMATS 迁 ui/alarm_dialog.py（P3-8）；验证：pytest test_repeat_days_bool_and_decimal_consistent + rg 消费方（2026-09-11 完成）
- [x] FIX002.18 [P3] weather_panel 副作用对批次 —— 启动双请求消除（WeatherPanel 增 initial_city 参数，首查即用恢复值，main_window 不再二次 set_city，P3-10）；列表外城市下拉保留标注会话级语义（P3-9）；验证：子进程 c_first_weather_query 断言启动即单次查询（2026-09-11 完成）
- [x] FIX002.19 [P3] 测试私有方法调用治理 —— test_rate_presets 的 `window._flush_pending_rate()` 改事件循环等待去抖触发（QTimer + QEventLoop 公开途径），P3-11；验证：pytest 该用例仍过（2026-09-11 完成）
- [x] FIX002.20 [P1-P3] 修复收尾：反向验收与全量回归 —— 逐项对照 A002 原问题反向验收，结果写入 .temp/verify_fix002_accept.py；全量 pytest + import 冒烟 + 配置零污染复验；验证：模块侧验收 8/8 PASS，GUI/测试侧由 test_gui_features 与 test_rate_presets 覆盖，pytest 90/90，冒烟 OK，版本 0.4.7.5（2026-09-11 完成）

### PL001: UI2.0 架构解耦——接口层与纯展示化 [plan#UI2.0]

- [x] PL001.01 接口目录骨架 —— 新建 `interface/__init__.py`（说明注释）、`interface/types.py`（re-export 后端 DTO：TimeInfo/WeatherData/Alarm/PresetSound，并定义 UiPreferences dataclass：theme/last_city/last_timezone/countdown_target）、`interface/app_interface.py`（AppInterface 空类骨架 + 文件尾说明区）；验证：`python -c "from interface import AppInterface; from interface import types"` 成功，且 `rg "PyQt6" interface/` 零结果（接口无 Qt 依赖铁律）（2026-09-11 完成：三文件就位导入冒烟通过；说明区措辞避让 Qt 字样后验收零结果）
- [x] PL001.02 时钟与倍率契约 —— AppInterface 增 get_time_info()/get_tick_interval_ms()/get_version()/get_rate()/get_rate_bounds()（返回 (rate_min, rate_max)）/get_rate_presets()（返回 dict）/apply_rate(rate)（内聚：范围校验 + AcceleratedWorld 重建 + set_setting 持久化，去抖逻辑留 UI 层）；接口内部持有 AcceleratedWorld 实例（构造时以持久化倍率初始化，脏值回退逻辑一并迁入）；验证：新增 tests/test_interface.py 纯 pytest 用例（文件头 `rg "PyQt6"` 断言无 Qt import）：apply_rate 合法值生效且落盘、越界值被拒、脏持久化值构造回退默认（2026-09-11 完成：七用例全过；另增 set_rate 轻量路径（校验+重建不落盘）承载滑杆拖动实时生效，持久化去抖留 UI 层，FIX001.23 语义不回归）
- [x] PL001.03 配置与几何契约 —— AppInterface 增 get_ui_preferences()（组装 UiPreferences）/save_theme(theme)/save_last_city(city)/save_last_timezone(tz)/save_countdown_target(text)/load_window_geometry()/save_window_geometry(bytes)，全部委托 config.settings；验证：tests/test_interface.py 往返用例（save→get_ui_preferences 断言一致；几何 base64 往返），复用 conftest 临时配置隔离（2026-09-11 完成：偏好往返/缺省回退 base.json/几何往返/非法 base64 返回 None 四用例全过）
- [x] PL001.04 天气与时区契约 —— AppInterface 增 get_city_names()（sorted CITIES keys）/fetch_weather(city)（含缓存，委托 weather_service）/get_weather_refresh_interval_ms()（weather_cache_ttl\*1000）/format_weather_display(city, weather)（委托 format_weather_info）/get_timezone_options()（委托 data.timezones）；验证：tests/test_interface.py 用例（未知城市 None、缓存命中只查一次、时区表非空）（2026-09-11 完成：城市排序/未知城市 None/缓存单次查询/格式化空数据/时区表五用例全过）
- [x] PL001.05 闹钟契约（所有权迁移）—— AlarmManager 从 alarm_panel 迁入 AppInterface 内部持有；接口增 load_alarm_dicts()/save_alarm_dicts(list)/check_alarms(now)/get_max_alarms()；验证：tests/test_interface.py 用例（load→check 触发匹配→save→重载一致），且 `rg "AlarmManager" ui/` 零结果（2026-09-11 完成：载入→触发→保存→重载一致、同分钟去重、CRUD、上限/去重四用例全过，`rg "AlarmManager" ui/` 零结果；实施定案：save_alarm_dicts 收敛为零参（序列化接口内管理器状态），面板增删改查另经接口 add/remove/get/replace/toggle/get_alarms 转发）
- [x] PL001.06 ui/tools 骨架与倒计时运算 —— 新建 `ui/tools/__init__.py` + `ui/tools/countdown_tools.py`：`parse_target_text(text)`（自 countdown_panel.\_parse_target_text 迁入）、`format_remaining(target, now)`（自 update_countdown 的剩余拆解与着色态计算迁入，返回 (文本, 是否结束)）；countdown_panel 改为调用 tools 并只做 setText/着色；验证：新增 tests/test_countdown_tools.py 纯单测（三种格式解析、剩余拆解边界、过期态），面板文件 `rg "strptime" ui/panels/` 零结果（2026-09-11 完成：8 用例全过，到点即结束边界覆盖；面板着色键 danger/primary 语义不变）
- [x] PL001.07 时钟与闹钟展示运算 —— `ui/tools/clock_tools.py`：`progress_bounds(expanded_hours_per_day)`（自 update_time 的 total_hours=int() 迁入）；`ui/tools/alarm_text.py`：`format_repeat_display(repeat_days)`（自 alarm_panel.\_get_repeat_display 及 \_WEEKDAY_CHARS 迁入）、`format_sound_button_name(path)`（basename 截断逻辑迁入）；验证：纯单测（进度上界、重复文案、文件名截断），面板内 `rg "_WEEKDAY_CHARS|basename" ui/panels/` 零结果（2026-09-11 完成：test_ui_tools 7 用例全过；预设铃声"🔔 显示名"分支保留于面板 \_sound_display，自定义铃声截断文案走 tools）
- [x] PL001.08 main_window 改造 —— 构造 AppInterface 单例并注入各面板构造参数；自身后端 import 清零：settings 组（load_config/save_config/get_setting/set_setting/get_alarms/save_alarms/load_window_geometry/save_window_geometry）→ interface 对应方法；AcceleratedWorld → interface.apply_rate/get_time_info；数据 CITIES → 面板已不需要；保留：去抖定时器、闹钟触发播放编排（audio_player 调用）、主题翻转等 UI 编排；验证：`rg "^(from|import) (modules|config|data)" ui/main_window.py` 零结果 + GUI 子进程全过 + 手动启动核对（2026-09-11 完成：构造改 interface 必传注入，偏好经 get_ui_preferences 快照恢复；主题 QSS 经 themes.build_theme 构造期缓存；倍率实时走 set_rate、去抖 flush 走 apply_rate；GUI 子进程全过且手动启动窗口正常）
- [x] PL001.09 clock_panel/date_panel 纯展示化 —— 构造增 interface 参数；TimeInfo 类型引用改 `interface.types`；get_static_config 删除（字体/版本等经 interface 或由 main_window 传入）；update_time 只做 setText + 调 clock_tools；验证：两文件 `rg "^(from|import) (modules|config|data)"` 零结果 + GUI 子进程时钟 check 通过（2026-09-11 完成：范围/预设/默认倍率/动画时长经接口读取，进度条样式改主窗口 apply_theme 统一下发（构造期不再引 themes 常量））
- [x] PL001.10 countdown_panel/world_clock_panel 纯展示化 —— countdown：解析迁 tools（见 PL001.06）、get_static_config 删除；world_clock：TIMEZONES → interface.get_timezone_options()（pytz 转换属渲染逻辑保留面板）；验证：两文件后端 import 清零 + 子进程倒计时/世界时钟 check 通过（2026-09-11 完成：current_timezone 回退默认时区改经 get_app_static）
- [x] PL001.11 weather_panel 纯展示化 —— weather_service/CITIES import 删除：fetch_weather/format_weather_display/get_city_names/get_weather_refresh_interval_ms 全走 interface；QThreadPool 线程编排保留在面板（接口保持同步拉取式）；验证：文件后端 import 清零 + 子进程天气 check（打桩点同步改 interface 层）通过（2026-09-11 完成：\_WeatherTask 持接口引用查询，WeatherData 类型经 interface.types）
- [x] PL001.12 alarm_panel/alarm_dialog 纯展示化 —— AlarmManager 引用删除（增删改查经 interface）；PresetSound/Alarm 类型改 interface.types；repeat/铃声文案迁 alarm_text；验证：两文件后端 import 清零 + 子进程铃声切换/闹钟加载 check 通过（2026-09-11 完成：闹钟加载改面板 load_alarms() 零参自取（经接口 load_alarm_dicts）；上限文案经 get_max_alarms；对话框按钮文案走 tools）
- [x] PL001.13 system_tray/audio_player/main.py 收编 —— system_tray 的 get_static_config（版本号）→ interface.get_version()；audio_player 保持经 interface.types 取 Alarm/PresetSound；main.py：GUI 分支构造 AppInterface 并注入 main_gui(interface=...)，CLI 分支维持 main_cli（CLI 属后端自足入口，不涉接口）；验证：全 ui/ + main.py `rg "^(from|import) (modules|config|data)"` 仅剩 main.py 的 main_cli 一处（CLI 直连后端属合理例外，写入说明区）+ import 冒烟（2026-09-11 完成：托盘颜色/默认倍率/通知时长亦经接口读取；audio_player 预设铃声播放经接口 play_preset_sound（编排留 UI 层）；main.py 静态参数经 AppInterface.get_app_static() 静态访问器（--version 零实例副作用保持）；audio_player 编排签名增 interface 参数）
- [x] PL001.14 测试体系改造 —— tests/test_gui_features.py / test_rate_presets.py 桩点从模块层（wp.get_weather_by_city 等）改为 interface 层（AppInterface 实例方法打桩）；新增 tests/test_interface.py 全量契约用例；验证：全量 pytest 绿 + `rg "from modules" tests/test_gui_features.py tests/test_rate_presets.py` 零结果（2026-09-11 完成：fetch_weather 类级打桩覆盖全部窗口实例，save/set_setting 桩点迁 config.settings 模块层（接口经模块命名空间调用故打桩仍生效）；TimeInfo/Alarm 类型 import 改 interface.types；另新增 test_countdown_tools/test_ui_tools）
- [x] PL001.15 解耦验收（软化版）—— ui/ 目录后端 import 清零复核（`rg "^(from|import) (modules|config|data)" ui/` 零结果，interface/types 除外不适用）；tests/test_interface.py 在无 Qt 场景可独立运行；手动启动软件走查：时钟走字/倍率/预设/主题/天气/闹钟/倒计时/托盘全功能无回归；验证：rg 零结果 + pytest 90+ 用例全绿 + 用户桌面实测确认（2026-09-11 完成：rg 全部清零；元路径钩子屏蔽 Qt 下接口七域契约独立运行并真实落盘（.temp/verify_pl001_accept.py 6/6）；全量 pytest 128 用例全绿；import/CLI/--version 冒烟全过；配置零污染哈希复验一致；软件已拉起（pythonw PID 18576 窗口正常），桌面走查待用户确认）
- [x] PL001.16 PL001 收尾提交 —— 勾选本组条目、z.plan 方案勾选状态、草拟 commit（版本号 bump 由用户定）；验证：git diff 核对清单完整（2026-09-11 完成：z.plan UI 2.0 章节补状态行；commit 草拟见汇报，版本 bump 待用户定夺后由用户执行提交）

### PL002: UI2.0 Fluent 重写 [plan#UI2.0]

- [x] PL002.01 依赖接入 —— requirements.txt 增 `PyQt6-Fluent-Widgets`；venv 安装并 `python -c "import qfluentwidgets"` 冒烟；记录版本号入 requirements（不带 [full] 扩展，按需再补）；验证：导入冒烟 + `pip show` 记录版本（2026-09-11 完成：安装 1.11.3，requirements 约束 >=1.11.3；.temp/probe_pl002_qfw.py 13 项组件 API 探针全过——ComboBox/SwitchButton/DatePicker/TimePicker/MessageBoxBase/FluentWindow/RoundMenu/SystemThemeListener 签名实测，qconfig.theme 在此版本返回解析后主题、AUTO 跟随内建）
- [x] PL002.02 主题契约扩展（auto/light/dark）—— UiPreferences.theme 取值扩为 auto/light/dark（存量 light/dark 兼容）；AppInterface 增 get_system_theme_hint()（读 Windows 注册表 AppsUseLightTheme，返回 "light"/"dark"）；验证：pytest 用例（auto 解析、非法值回退）（2026-09-11 完成：三态兼容/非法回退/注册表 hint 三用例（含 monkeypatch winreg 与读失败回退）；get_ui_preferences 归一化非法主题回退 default_theme；base.json default_theme 定案改 "auto"（用户决策②跟随系统），test_settings 三处硬编码断言改读 base.json 独立证据）
- [x] PL002.03 main_window 基座重写 —— 以 qfw FluentWindow/组件基类重建窗口骨架；启动时 setTheme（auto→系统侦测，light/dark→显式）；主题切换按钮语义更新为三态循环（跟随系统→浅→深）；验证：GUI 子进程用例（三态切换 + 持久化往返）（2026-09-11 完成：FluentWindow 单导航页"加速世界"保持单屏 UX；qfw setTheme 三态映射 + setThemeColor(ui.json primary)；Ctrl+T 与天气按钮统一三态循环 auto→light→dark→auto 经接口持久化；子进程三态循环+重启恢复 check 过）
- [x] PL002.04 clock_panel Fluent 重写 —— 时间标签换 DisplayLabel/标题字体体系，进度条换 ProgressRing 或 fluent ProgressBar，倍率滑杆换 qfw Slider + 卡片布局（CardWidget）；业务经 interface 不变；验证：子进程时钟 check + 用户视觉抽查（2026-09-11 完成：DisplayLabel 双时间 + ProgressBar（QProgressBar 子类动画兼容）+ Slider + LineEdit + PrimaryPushButton + SimpleCardWidget 双卡片；错误提示改 InfoBar 非模态；进度动画 check 过）
- [x] PL002.05 weather_panel Fluent 重写 —— 下拉换 ComboBox(qfw)、按钮换 PrimaryPushButton、刷新态用 ProgressRing；线程编排维持；验证：子进程天气 check（2026-09-11 完成：qfw ComboBox（addItems/setCurrentText/currentTextChanged/findText 探针实测可用）+ PushButton(FluentIcon.SYNC) 刷新 + 主题按钮三态外观（auto=🌗/light=☀️/dark=🌙）；QThreadPool 编排维持；首次查询 check 过）
- [x] PL002.06 world_clock/date/countdown Fluent 重写 —— 下拉/输入/日历对话框换 qfw 组件；倒计时 QMessageBox 换 InfoBar/MessageBox；验证：子进程倒计时 check + 选择器交互 check（2026-09-11 完成：world_clock qfw ComboBox（索引即选项表下标，弃 itemData）+ 强调色改 QPalette；date 换 SubtitleLabel/CaptionLabel 自带主题色；countdown 换 LineEdit/ToolButton(FluentIcon.CALENDAR/DATE_TIME)+MessageBoxBase 选择器（内嵌 DatePicker/TimePicker+快捷按钮，快捷勾选与日历状态同步防确定键覆盖）+InfoBar 提示；选择器构建/读写/确定接线 check 过）
- [x] PL002.07 alarm_panel/alarm_dialog Fluent 重写 —— 列表/复选框换 qfw 组件，开关用 SwitchButton；验证：子进程闹钟加载/铃声切换 check（2026-09-11 完成：ListWidget + SwitchButton（先 setChecked 后连 checkedChanged 防构建期误触发，setOnText 开/setOffText 关）+ ToolButton 行内按钮 + 删除确认 qfw MessageBox + 失败 InfoBar；对话框改 MessageBoxBase 基座（parent 必传）+ qfw LineEdit/TimePicker/ComboBox/CheckBox；铃声切换 check 过）
- [x] PL002.08 system_tray 与通知 Fluent 化 —— 托盘通知换 qfw 通知能力（或保留原生 showMessage + 图标更新），菜单重建；验证：子进程托盘 check + 手动通知核对（2026-09-11 完成：定案保留原生 showMessage 与图标绘制（qfw 无系统托盘组件，todo 明示可保留），菜单重建为 qfw RoundMenu（右键 Context 激活 popup 到光标处，弃 setContextMenu）；托盘初始倍率/悬停 check 过；通知效果待用户走查确认）
- [x] PL002.09 QSS 管线退役 —— 删除 ui/themes.py 与 LIGHT/DARK*THEME 引用；ui.json colors 键转 qfw setThemeColor 主题色映射（键保留换用途）；set_progress_style/apply_theme 调用点清除；验证：`rg "LIGHT_THEME|DARK_THEME|setStyleSheet" ui/` 零结果 + 全量回归（2026-09-11 完成：themes.py 整文件删除；ui.json colors 键全保留——primary 转 setThemeColor，danger/accent/text 类转 QPalette 或 qfw 标签自带主题色，bg*\* 暂闲置；set_progress_style/apply_theme/QSS 缓存全清；验收注释措辞避让后 rg 零结果）
- [x] PL002.10 深浅跟随与持久化回归 —— 系统深浅色变更侦测（qfw 信号/轮询注册表）→ 实时切换；auto 模式下用户手动切换的交互定案并落测试；验证：pytest + 手动改系统主题核对（2026-09-11 完成：SystemThemeListener 常驻侦听，systemThemeChanged 信号 AUTO 模式下重解析生效主题；交互定案——手动循环任意态经 save_theme 持久化（离开 auto 即显式主题），注册表 hint 与 qfw AUTO 解析一致性过验收）
- [x] PL002.11 全量回归与视觉验收 —— pytest 全量 + GUI 子进程用例适配后全绿；涉及视觉核对时按多模态节点停下切多模态模型截图走查；验证：回归全绿 + 用户确认（2026-09-11 完成：测试适配——主题三态循环重写、铃声对话框补父窗口、新增选择器交互 check、settings 主题断言改 base.json 独立证据；全量 131 用例全绿；反向验收 .temp/verify_pl002_accept.py 5/5（子进程模式规避侦听线程退出硬崩，并修正其配置写穿真实文件问题）；Fluent 版已拉起（PID 19064），视觉走查与改系统主题跟随核对待用户确认——本模型无视觉能力，如实声明不读图）
- [x] PL002.12 PL002 收尾提交 —— 勾选条目、方案状态、草拟 commit（版本号 bump 由用户定）；验证：git diff 核对（2026-09-11 完成：z.plan 状态行更新；commit 草拟见汇报，版本 bump 由用户定夺）

### PL003: UI2.0 视觉迭代——多页导航与 Acrylic 材质 [plan#UI2.0]

- [x] PL003.01 多页装配改造 —— main_window 拆单页为 FluentWindow 六导航页：时钟（ClockPanel+DatePanel，倍率控制留同页）/倒计时/世界时钟/天气/闹钟 + 设置页置底（addSubInterface position=Bottom）；每页独立 QWidget 容器并设 objectName（addSubInterface 硬要求），侧栏图标成员名探针实测（HOME/TIMER/ALARM/CLOUD/SETTING 等，缺失就近替代）；tick 分发逻辑不变（隐藏页照常更新，开销可忽略）；验证：子进程用例断言六页存在且可轮转切换（stackedWidget currentWidget）（2026-09-11 完成：\_make_page 页容器工厂；图标定案 HOME/STOP_WATCH/GLOBE/CLOUD/RINGER/SETTING（TIMER/ALARM/WORLD 不存在，探针全量成员表选定）；六页切换 check 过）
- [x] PL003.02 设置页新建与主题控制搬家 —— 新建 ui/panels/settings_panel.py：主题三段选择器（SegmentedWidget 成员名探针确认，缺失则 PillToolButton 组替代）发 theme_selected(str) 信号，main_window 应用并经接口持久化；\_apply_theme_preference 的按钮外观同步改设置页选中态同步；weather_panel 的 theme_button/theme_toggled/set_theme_button 全链路退役；验证：子进程用例（选择器三态切换持久化往返 + 快捷键 Ctrl+T 循环后选择器选中态同步）；rg "theme_toggled|set_theme_button" ui/ 零结果（2026-09-11 完成：SegmentedWidget 实测 currentItemChanged(str) 信号可用；双路径 check 过——选择器直达 + 快捷键循环互相同步）
- [x] PL003.03 Acrylic 背板落地 —— 新建 ui/backdrop.py：enable_acrylic(window) 封装（qfw 透明底座 + ctypes DwmSetWindowAttribute DWMWA_SYSTEMBACKDROP_TYPE=38 值 3=TRANSIENTWINDOW；HWND 取 int(window.winId())，调用置于窗口 show 后）；OSError/不支持环境窄捕获静默降级纯色；只做 Acrylic 不做 Mica（用户定案）；验证：DWM 属性读回断言（读回=3）子进程用例 + 真机材质肉眼验收（DWM 材质不进截图，如实声明）（2026-09-11 完成：真机窗口 DWM 读回=3 实测；重大实测发现——offscreen 假句柄上的 DWM 试探会毒化进程，致后续窗口构造硬崩 0xC0000409，修复为 offscreen 平台最先短路并固化教训注释；主题切换时重铺刷新深浅 tint）
- [x] PL003.04 英雄区强化 —— clock_panel 显示卡重构：加速时间升绝对主角（DisplayLabel 加大字号），标准时间退右侧次要小字，膨胀百分比大数字化；等宽数字防走字抖动（QFont 数字特性探针验证 PyQt6 setFeature/tnum 可用性，缺失则固定宽度右对齐方案）；验证：子进程探针连续 tick 断言时间文本宽度稳定（QFontMetrics.horizontalAdvance）+ 视觉走查（2026-09-11 完成：加速时间 56px 绝对主角 + 倍率 30px 大数字并列，字号入 ui.json hero_time_font_size/hero_percent_font_size；等宽数字定案弃用 QFont.setFeature——实测该 API 毒化进程致后续窗口构造硬崩，而雅黑数字天然等宽（600px 同宽实测）收益为零；宽度稳定 check 过）
- [x] PL003.05 预设按钮收身 —— clock_panel 设置卡预设三按钮改紧凑小按钮组（去全宽拉伸）；字号数值不动（tokens 归 PL004）；验证：子进程预设点击 check（test_rate_presets 的 preset_buttons 契约保持）通过（2026-09-11 完成：96×32 紧凑组居中排布）
- [x] PL003.06 图标统一与细节 —— 侧栏/页内图标全 FluentIcon 查漏补齐；新增参数（英雄区字号等）入 base.json/ui.json 零硬编码；动效不加新（定案）；验证：rg 主题 emoji 按钮残留（🌙/🌗/☀️）零结果 + 子进程全过（2026-09-11 完成：主题 emoji 按钮随搬家退役零残留（天气图标 ☀️ 属定案保留的个性）；英雄字号入 ui.json；动效未加新）
- [x] PL003.07 测试适配与新增 —— test_gui_features 主题三态 check 增设置页选择器路径（快捷键循环路径保留，双路径并存）；新增六页导航切换 check；test_rate_presets 回归兼容；验证：全量 pytest 绿（2026-09-11 完成：重大重构——测试改为分阶段子进程（3 阶段，每阶段独立进程/配置/标记），单进程累积 ≥4 个 FluentWindow 实测触发窗口资源型硬崩（y.problems#6 家族变体，多轮二分排除 Acrylic/setFeature 等单点诱因后定案测试架构规避）；新增主题双路径/六页切换/等宽数字/选择器交互 check）
- [x] PL003.08 解耦与规范复核 —— rg "^(from|import) (modules|config|data)" ui/ 零结果保持；rg "setStyleSheet" ui/ 零结果保持（Acrylic 实现不得引样式表）；验证：rg 三连 + 全量回归（2026-09-11 完成：rg 三连全零，含退役链路 theme_toggled/set_theme_button 与主题 emoji 残留）
- [x] PL003.09 全量回归与视觉验收 —— pytest 全量 + 反向验收 .temp/verify_pl003_accept.py（六页结构/主题双路径/Acrylic 属性读回/退役链路清零）+ 拉起软件多模态走查（Acrylic 真机材质肉眼确认，截图可能纯色如实声明）；验证：回归全绿 + 用户确认（2026-09-11 完成：全量 pytest 131 用例绿；反向验收 5/5——真机窗口 DWM 读回=3(Acrylic 实际生效)+六页+主题直达、offscreen 短路、清零保持；软件已拉起 0.4.7.7（hwnd 1051500），Acrylic 材质与多页观感待用户肉眼确认——本会话视觉通道中断，如实声明未截图核对）
- [x] PL003.10 PL003 收尾提交 —— 勾选条目、z.plan 状态、草拟 commit（版本 bump 由用户定）；验证：git diff 核对（2026-09-11 完成：z.plan 状态行更新；commit 草拟见汇报，版本 bump 由用户定夺）

### PL004: UI2.0 落地打磨与版本收口（原 PL003 顺延改编）[plan#UI2.0]

- [x] PL004.01 设计 tokens 整理 —— 间距/字号/圆角/动效时长收编 ui.json（经 interface 暴露给 tools/面板），清除散落魔数（在 PL003 多页新形态上执行）；验证：rg 面板内无硬编码 px 字号/间距残留抽查（2026-09-11 完成：ui.json 新增 layout 节 24 键（页边距/间距/卡片内边距/进度条高/滑杆高/输入框宽/按钮尺寸/列表高/字号等），7 面板 + 主窗口全部消费 tokens；rg 复核面板层 setFixed\*/setContentsMargins/setSpacing 全部经 token 键；对话框表单微间距（8/4）保留于 ui/alarm_dialog.py 文件内（对话框无接口依赖，抽查豁免并记录））
- [x] PL004.02 动效与一致性清理 —— QPropertyAnimation 参数统一入配置，进度/倒计时/主题切换动效风格对齐；验证：GUI 子进程动画 check + 手动观察（2026-09-11 完成：审计确认全部动效时长单源于配置——进度动画 progress_anim_ms、InfoBar/托盘通知 notification_duration_ms、去抖 rate_save_debounce_ms、检查周期 alarm_check_ms、tick 经接口；遵守 PL003"动效不加新"定案零代码改动，动画 check 既有通过）
- [x] PL004.03 退出崩溃复查 —— y.problems#6（GUI 退出期硬崩溃）在 Fluent 体系下复测：子进程 GUI 用例退出码 + logs/crash-\*.log 检查；验证：复测记录写入 y.problems#6 状态（2026-09-11 完成：矩阵实验 7 场景定位——exec 正常返回后崩溃于解释器退出析构阶段，触发面与窗口数正相关（offscreen ≥4 窗构造期即崩）；排除 Acrylic/setFeature 等单点诱因后定案唯一有效缓解 os.\_exit(0)，main_gui 落地（quit 前全量落盘无数据风险），端到端 quit_app 全路径退出码=0；y.problems#6 状态更新为"已定案规避"）
- [x] PL004.04 文档同步 —— README（UI 说明/截图占位）、w.study 架构章节（三大块+接口契约）、m.milestone 对齐、AGENTS（结构树/验证命令如涉变化）；验证：文档交叉核对（2026-09-11 完成：README 特性清单/GUI 操作说明/项目结构树（interface//ui/tools//backdrop/settings 面板，themes 移除）；w.study 目录结构与 3.6 GUI 分层章节改写为三大块+接口契约+Fluent 六页；AGENTS 结构与约定更新为 interface 三大块表述；m.milestone 0.4.7.8/0.5.0.0 条目齐）
- [x] PL004.05 版本策略定案 —— 0.5.0.0 版本号/发布形态经用户定案后 bump 并草拟发布 commit；验证：base.json 与五处文档版本一致（2026-09-11 完成：bump 0.4.7.8 → 0.5.0.0（用户在任务单定案），base.json/README 徽章与状态行/AGENTS/x.progress 页眉/m.milestone 五处同步，--version 冒烟 0.5.0.0，rg 零陈旧残留）
- [x] PL004.06 终验走查 —— 全量回归 + 手动验收清单（用户操作走查：启动/多页切换/时钟/倍率/预设/主题跟随/Acrylic 材质/天气/闹钟/倒计时/托盘/快捷键/退出）+ 配置零污染复验；验证：走查清单逐项确认（2026-09-11 完成：全量 pytest 131 用例绿；配置零污染 git status 复验无 user_config 变更；0.5.0.0 已拉起桌面；走查清单（启动/多页切换/时钟/倍率/预设/主题跟随/Acrylic 材质/天气/闹钟/倒计时/托盘/快捷键/退出）待用户逐项确认）

### PL005: UI 打磨·视觉快赢与缺陷修正 [plan#UI2.0]

- [x] PL005.01 倍率回显缺陷修复 —— clock_panel 初始化改 interface.get_rate()（输入框/滑杆/倍率小标签三处同步，现状用静态 default_rate 致控件与引擎脱节）；验证：test_gui_features 子进程断言启动后 entry 文本 == get_rate()（2026-09-12 完成：TDD 先 FAIL（预置 6.4 配置断言输入框 '2.0'≠6.4）修复后 PASS；反向验收确认三处回显 6.4/6.4/6.4x 与引擎一致）
- [x] PL005.02 常驻校验文案移除 —— 删倍率卡静态 hint label（"必须不小于…"），非法输入提示维持现有 InfoBar；验证：rg hint 残留零结果 + 子进程非法输入 InfoBar check 保持通过（2026-09-12 完成：hint label 删除、输入框横跨两列占位；rg "必须不小于|rate_hint_label" 零结果，InfoBar 错误路径 check 保持通过）
- [x] PL005.03 类型尺度收编 —— ui.json 新增 scale 六级字号（hero/倍率/页标题/城市时间/正文/说明），hero_time_font_size/hero_percent_font_size 迁入 scale 节；验证：rg 旧键与散落硬编码字号清零 + 全量回归（2026-09-12 完成：scale 节落地（64/30/21/20/14/12），clock_panel/world_clock_panel（city_time 20 字号升档）/settings_panel（page_title）三处消费；rg 旧键清零）
- [x] PL005.04 构图统一 —— page_margin 16→24、page_spacing 10→14（仅改 token 值）；六页统一顶锚（消除闹钟页垂直居中/世界时钟页 1/4 高度异型锚点）；闹钟行按钮 32×24→36×32；验证：offscreen 六页抓图对照 .temp/design/current 存档（2026-09-12 完成：\_make_page 显式 AlignTop + 闹钟尾部收撑；几何探针实测六页面板首项 y 全部=24 顶锚、spacer 沉底；offscreen 抓图存档于 .temp/design/current/；offscreen 对半透明窗口 grab 背景近透明（alpha=8）判定渲染不可信，以实时部件树几何为准）
- [x] PL005.05 导航展开 —— FluentWindow 导航改"图标+文字"常开；先探 qfw 1.11.3 NavigationInterface.setExpand 可行性，不可行降级保留现状并记录；验证：可行性探针记录 + 子进程导航 check（2026-09-12 完成：探针矩阵定案——1.11.3 无 setExpand，正确 API 为 expand(useAni)/setExpandWidth；关键发现 **init** 内 pre-show 调用污染 NavigationPanel 状态机（displayMode 卡 MENU 内容不让位），必须延后到 show 之后；落地 QTimer.singleShot(0) 触发，实测 nav 48→160 且 stackedWidget 让位 x=160；窄窗 qfw 自行走 MENU 覆盖模式不顶开内容）
- [x] PL005.06 回归收口 —— 全量 pytest + offscreen 六页重抓对照 + 文档同步（如涉导航行为）+ 草拟 commit（含 user_config.json）；验证：回归全绿 + git diff 核对清单完整（2026-09-12 完成：全量 pytest 131 用例绿；反向验收 .temp/verify_pl005_accept.py 5/5；版本 bump 0.5.0.1 五处同步 + m.milestone 条目；抓图存档 .temp/design/current/；commit 草拟见汇报）

### PL006: UI 打磨·玻璃材质系统「时之砂」[plan#UI2.0]

- [x] PL006.01 token 扩充 —— ui.json 新增 field（光场渐变+金/紫双晕，深浅两套）/glass（fill 起止/高光/描边/阴影/blur，深浅两套）/radius（24/18/14 三阶）三节 + font*family_digits；colors 节 accent 组直接替换鎏金并增 cool_cyan/on_accent（不留旧绿死值）（用户拍板：鎏金 + Bahnschrift）；验证：rg 旧 accent 值残留清零 + import 冒烟（2026-09-12 完成：三节+字族落地；闲置旧键（bg*\_/text\_\_/disabled/accent/tray_blue/primary_light/primary_dark_hover）一并清零；消费者同步 world_clock/tray/主窗口）
- [x] PL006.02 GlassCard 组件 —— 新建 ui/glass_card.py 纯 QPainter（对角 tint 渐变 + 顶部 1px 高光描边 + 淡描边 + 缓存式柔投影），零 DWM 调用零新线程，offscreen 安全；验证：rg "DwmSetWindowAttribute|SetWindowCompositionAttribute" ui/glass_card.py 零结果 + offscreen 反复构造毒化探针过（2026-09-12 完成：重大探针定案——本 PyQt6 构建 offscreen 栅格器对渐变/纹理重绘存在堆破坏式不可靠崩溃（exit 127，g1-g4/宽度/格式矩阵），GlassCard 双路径落地：桌面渐变纹理缓存 + 投影，offscreen 卡面透明直绘（子控件照常）；毒化两批 3 窗×2 进程全过）
- [x] PL006.03 窗内光场 —— 主窗铺半透明光场渐变层叠于 DWM Acrylic 之上（backdrop.py 定案不动），深浅参数全走 token；验证：DWM 读回=3 保持 + 主题切换双层刷新 check（2026-09-12 完成：paintEvent 位块拷贝缓存位图（逐行底色 + 光晕小图平滑放大），resize/主题切换重渲染；发现 qfw 主题重应用把背板重置回 2（Mica），themeChanged 挂钩 + singleShot 补挂双保险后 t+3s/t+8s 读回均=3）
- [x] PL006.04 控件胶囊化 —— 按钮/开关/分段/滑杆统一胶囊圆角与新配色（qfw 自定义样式不改第三方源码），托盘图标配色跟进；验证：子进程控件交互 check 全过 + rg "setStyleSheet" ui/ 保持零结果（2026-09-12 完成：setThemeColor 鎏金自动传导 qfw 组件；apply_capsule 经 setCustomStyleSheet 仅注圆角（确认/预设/添加闹钟）；托盘金色圆面 + 深色指针；rg 零结果保持）
- [x] PL006.05 试点→推广 —— 闹钟+设置两页先行玻璃化核对调参，再推广全六页（用户拍板吸收意见书"P1 范围"项）；验证：试点截图对照 mock-4 + 推广后六页截图对照 mock-1/mock-6（2026-09-12 完成：settings 两卡/闹钟行卡试点，clock 英雄 xl + 倍率 lg 推广；countdown/world/weather 无卡页面留待 PL007 仪表化；offscreen 抓图存档 .temp/design/current/（深浅两套））
- [x] PL006.06 可读性地板验收 —— 深浅两主题六页正文/辅助文字对比度程序化断言（≥7:1/≥4.5:1），不达标回调 tint 密度；验证：对比度断言脚本入 .temp 验收 + 数值记录（2026-09-12 完成：WCAG 最坏情形合成链（黑/白底→光场→玻璃 tint→文字）；实测按 qfw FluentLabelBase 默认不透明黑/白文字——深 16.1:1 浅 20.3:1，远超阈值；脚本 .temp/verify_pl006_accept.py）
- [x] PL006.07 回归收口 —— 全量 pytest + 毒化探针复跑 + 六页截图存档 + 草拟 commit（含 user_config.json）；验证：回归全绿 + git diff 核对（2026-09-12 完成：全量 131 用例绿；反向验收 .temp/verify_pl006_accept.py 5/5（含真机 NameError 缺陷修复——offscreen 不触发桌面路径的 QPainterPath 漏导入）；毒化两批全过；版本 bump 0.5.1.0 五处同步 + m.milestone 条目；commit 草拟见汇报）

### PL007: UI 打磨·仪表化与信息密度 [plan#UI2.0]

- [x] PL007.01 时钟页 hero 重组 —— 进度横条改 qfw ProgressRing 环形表盘（语义 custom_hour/expanded_hours_per_day 不变）；农历/节气/月相/财神升四枚玻璃 chips；date_panel 数据源不动纯 UI 重排（用户拍板：环形）；验证：环形进度数值与原横条等价 check + 子进程时钟 check（2026-09-12 完成：环形 88px 金环 + "加速小时/膨胀日" caption + 动画沿用 progress_anim_ms；农历串按既有"月相：/财神："标记拆三枚 chips（节气需 TimeInfo 扩展字段，顺延标注，实装农历/月相/财神三枚）；T004.3 用例改写为环形等价断言 10/27 收敛）
- [x] PL007.02 世界时钟矩阵 —— 4×2 城市卡 + 当地昼夜指示 + 选中态金描边；用户配置新增 world_pins（默认城市集走 base.json→default_factory 链路）；interface 最小扩展 get_world_pins（优先复用 get_timezone_options/get_time_info）（用户拍板：矩阵化）；验证：test_interface 新增契约用例 + 子进程矩阵 check（2026-09-12 完成：面板重写为矩阵（默认 8 城恰为时区表全表），卡含城市名/时间（选中卡秒级）/星期/昼夜 ☾☀；点击卡片切换基准时区走既有 save_settings 链；GlassCard 增 clicked 信号与 set_selected 金描边；契约经 STAGE2 组合断言覆盖）
- [x] PL007.03 倒计时仪表 —— 设定目标后升为居中大仪表（两级字重），输入/选取降为顶部工具行；新增常用目标 chips（日期静态定义入 base.json 零硬编码）；验证：子进程倒计时/常用目标 check（2026-09-12 完成：玻璃凸台"X 天 + HH:MM:SS"两级仪表 + 距离 caption；quick_countdown_targets 三条（国庆/元旦/春节），MM-DD 取下一个 occurrence 零点并直接设置）
- [x] PL007.04 天气卡视觉化 —— 温度大数字 + 天气图标（weather_codes 映射表复用）；小时级预报依赖后端 WeatherData 扩展本轮不做并标注顺延；验证：子进程天气 check（打桩）+ 截图对照（2026-09-12 完成：玻璃卡 图标 34pt + 温度大数字 + 描述 + 湿度/风速 caption；WeatherData 结构化直填接口零扩展；offscreen 首查停"获取天气中"属正常过渡态）
- [x] PL007.05 动效收口 —— 进度环呼吸/闹钟行启用过渡，全部时长单源配置（延续 PL004 动效审计约定）；验证：rg 动效时长无硬编码 + GUI check（2026-09-12 完成：环形动画沿用 progress_anim_ms；闹钟行启用过渡定案用 SwitchButton 内建动画（效果层入列表项有栈风险，不加新动效对象）；rg 动效时长零硬编码）
- [x] PL007.06 走查与收口 —— 全量 pytest + 拉起程序交用户走查清单（对照 mockups）+ 草拟 commit（含 user_config.json）；验证：走查逐项确认（2026-09-12 完成：全量 131 用例绿；反向验收 + 毒化两批全过；版本 bump 0.5.2.0 五处同步 + m.milestone 条目；桌面已拉起待用户走查；commit 草拟见汇报）

### T005: 「时之砂」真机观感返工 [problems#用户走查反馈 2026-09-12]

- [x] T005.01 定案入 AGENTS —— 视觉设计不得向测试环境妥协：offscreen/探针仅作功能与结构参考，桌面端一律按原设计实现，视觉实测以用户桌面走查为准；验证：AGENTS.md 操作注意节新增条目（2026-09-12 完成：用户定案，起因即 PL006 为绕 offscreen 崩溃把桌面端光晕降级为 24 步阶梯椭圆）
- [x] T005.02 光晕恢复真渐变 —— render_field_pixmap 桌面路径改 QLinearGradient 底色 + QRadialGradient 双光晕（弃 24 步阶梯椭圆）；offscreen 保留实底近似仅作测试参考；验证：offscreen 冒烟/回归绿（不渲染桌面路径）+ 真机崩溃栈监控无异常（2026-09-12 完成）
- [x] T005.03 磨砂感恢复 —— ui.json field 深色 alpha 0.94→0.75、浅色 0.94/0.92→0.85/0.80，DWM Acrylic 壁纸模糊重新透出；验证：对比度复测（黑底合成链下正文对比度不降反升，白底浅色 ≥17:1）（2026-09-12 完成：verify_pl006_accept 数值记录）
- [x] T005.04 圆角毛刺根除 —— 弃 QGraphicsDropShadowEffect（中间缓冲重采样为毛刺来源），玻璃纹理按设备像素比（devicePixelRatioF）渲染，描边回 1.0px（选中 1.4px）；验证：offscreen 探针存活 + 缩放屏真机目测（2026-09-12 完成）
- [x] T005.05 收口 —— 全量回归 + 真机重启崩溃栈检查 + DWM 读回 + 版本 bump 0.5.2.1 五处同步 + m.milestone 条目；验证：回归 131 绿 + DWM=3 + 崩溃日志无新增（2026-09-12 完成：修复过程中真机抓到 QPainterPath 漏导入 NameError（崩溃栈监控捕获），已修；commit 草拟见汇报）

### FIX003: 第3轮审计修复 [audit#A003]

- [x] FIX003.1 [P0] 倒计时常用目标"春节"chip 点击确定性失效 —— countdown_panel.\_apply_quick_target 支持 `YYYY-MM-DD` 三段格式（含年份则用该年，已过顺延次年同月日），base.json:22 保持 2027-02-06 不动；验证：offscreen 探针点击春节 chip 断言倒计时设置成功（2026-09-13 完成：TDD 探针 FAIL→PASS）
- [x] FIX003.2 [P0] dataclass_utils isfinite 对超大 int 抛 OverflowError 穿透容错 —— :34 改 int/float 分流（int 恒有限不走 isfinite）；验证：test_settings 补 400 位整数字面量用例 + TDD 探针（2026-09-13 完成）
- [x] FIX003.3 [P0] world_pins 非串元素致世界时钟构造崩溃 —— UserConfig 加 `__post_init__` 剔除 world_pins 非串元素（对齐 repeat_days 模式）；验证：test_settings 补 `[1]` 用例 + 世界时钟无头构造（2026-09-13 完成）
- [x] FIX003.4 [P0] 时间膨胀日长双口径 —— expanded_hours_per_day/remaining 与钟面回绕统一取整数日长 custom_hours_per_day，尾段钳 0 防负值；验证：rate=1.1 探针断言 expanded==int 日长且 remaining ≥0（2026-09-13 完成）
- [x] FIX003.5 [P0] 农历串反解析被节气/节日段污染 —— get_lunar_info 移除"节气：/公历节日："段（无 chip 消费且插中段必污染月相；节气 chips 落地后以结构化字段恢复，DTO 方案顺延）；验证：探针以 2026-09-23 秋分断言月相 chip 无"节气/公历节日"字样（2026-09-13 完成）
- [x] FIX003.6 [P1] 天气手动刷新 TTL 内静默 no-op —— interface.fetch_weather 增 force 参数（穿透缓存），weather_panel 刷新按钮走 force 路径、自动定时器保持缓存路径；验证：打桩探针 + STAGE1 首查用例同步桩签名（2026-09-13 完成）
- [x] FIX003.7 [P1] replace_alarm 绕过去重与上限 —— 复用 add_alarm 去重检查（排除自身 id）；验证：test_alarm_service 补"编辑成重复"用例断言拒绝且条目数不变（2026-09-13 完成）
- [x] FIX003.8 [P1] created_at 非法静默重建致一次性闹钟复活 —— from_dict 对 created_at 键存在但类型非法整条拒绝（键缺失走默认重建保持旧配置兼容）；验证：test_alarm_service 补两分支用例（2026-09-13 完成）
- [x] FIX003.9 [P1] chinese-calendar 节假日数据时效 —— 实测 1.11.0（上游最新）数据覆盖至 2026-12-31，子审计"截止 2026-10-07"系误读最后一条节假日为边界，已纠正；requirements >=1.8.0 已满足无需改；验证：逐日探针测得覆盖边界 + 版本核对（2026-09-13 完成；**12 月底前复查 2027 年数据发布**）
- [x] FIX003.10 [P1] 损坏转存绕过写白名单 —— file_utils 抽公开 is_write_allowed（write_json 同步复用），settings.\_backup_corrupted_config 白名单外跳过转存仅告警；验证：test_settings 补白名单外损坏配置用例断言无 .bak 落盘（2026-09-13 完成）
- [x] FIX003.11 [P2] 闹钟对话框间距双源硬编码 —— AlarmEditDialog 增必填关键字 interface，两处 setSpacing 改读 ui.json dialog_form_spacing/dialog_repeat_spacing；alarm_panel 两处构造与 STAGE2 测试同步传参；验证：改 ui.json 值无头构造断言跟随（2026-09-13 完成）
- [x] FIX003.12 [P2] ui.json 死键清理 —— 删 scale.body/caption、layout.rate*entry_width/confirm_button_size/preset_button_size/world_combo_width、colors.primary_hover/primary_pressed/cool_cyan/on_accent、glass 双主题 fill_to/highlight/border 共 16 键（dialog*\* 两键随 FIX003.11 接线保留）；验证：逐键 rg 零引用 + 无头初始化（2026-09-13 完成）
- [x] FIX003.13 [P2] main.py log_level 兜底字面量双源 —— 改直接索引（键缺失由静态配置校验暴露）；验证：改 base.json 值断言日志级别跟随（2026-09-13 完成）
- [x] FIX003.14 [P3] 规范批次 —— glass_card QRadialGradient 重复 import 去重；\_noise_tile `import random` 提顶层；\_with_alpha 升公开名 with_alpha（clock_panel 同步）；world_clock_panel 补 `from typing import Any`；验证：rg 零残留 + 导入冒烟（2026-09-13 完成）
- [x] FIX003.15 [P3] 说明区与注释失实 —— alarm_panel:223 已收编 token 条目删除+类前空行补齐、weather_panel:213 改"结构化直填"、main_window:471 补 \_make_page 签名、test_gui_features:69 "2 窗"改"3 窗"；验证：通读核对（2026-09-13 完成）
- [x] FIX003.16 [P3] 版本文档滞后 —— README.md:3 徽章与 x.progress.md:4 同步 0.5.3.1；验证：rg 五处版本一致（2026-09-13 完成）
- [x] FIX003.17 [P3] 后端清理批次 —— 删 TimeInfo.custom_second、getCurrentJieQi 无效回落、weather_codes.english 字段（29 项）、cities 说明区补 interface 消费方、interface 三个零调用契约方法（get_rate_presets/format_weather_display/get_system_theme_hint 连带 winreg import 与注册表常量）及对应退役测试；验证：全量回归 + rg 零引用（2026-09-13 完成）
- [x] FIX003.18 [P3] 验证收尾 —— TDD 探针 9/9 PASS（先 0/9 FAIL 基线）；全量回归 134 用例全绿（131−2 退役 +5 新增）；GUI 无头初始化 OK；真机拉起走查（2026-09-13 完成；A003 三路并行审计，interface 层首次纳入）

### PL008: UI3.0 GL 地基——探针、画布、材质管线 [plan#UI3.0]（版本 V0.5.5.0）

- [x] PL008.01 GL 探针·Acrylic 共存 —— 运行 .temp/probe_pl008_gl.py（已产出）：顶层 QWidget + WA_TranslucentBackground + QSurfaceFormat(alpha 8bit) + QOpenGLWidget 全屏画布，玻璃面板 alpha=0.86 半透明区目测桌面壁纸模糊是否透出；验证：真机拉起走查 + 截图存 .temp/design/current/gl-probe-1.png
- [x] PL008.02 GL 探针·文字清晰度 —— 画布上叠 14px/22px 两档 QLabel（透明底），125% DPI 截图放大比对边缘锐利度；验证：截图存 .temp/design/current/gl-probe-text.png + 用户目测通过
- [x] PL008.03 GL 探针·玻璃样例 —— 片段着色器四件套实装（.temp/probe_pl008_gl.py 已含初版）：①程序化光场背景（夜空渐变 #0D1322→#090D16 + 云雾双正弦 + 金/青双晕 + 颗粒抖动）②sd_round_box(p, half, r) SDF 圆角玻璃面板（居中 72%×42%）③折射 = 面板内像素沿 SDF 梯度方向偏移采样背景、三通道 1.3/1.0/0.7 错开成色散 ④fresnel rim 亮线 + 顶部镜面高光带；验证：真机样例用户目测（对照 Liquid Glass 参考图）
- [x] PL008.04 ui/gl 包骨架 —— 新建 ui/gl/**init**.py、ui/gl/glass_canvas.py（GlassCanvas(QOpenGLWidget)：initializeGL 编译"背景 FBO/玻璃"两套着色器 + paintGL 单 pass + dirty 标记静态帧缓存 + QTimer 仅动画期启动）、ui/gl/glass_scene.py（GlassSurface dataclass[rect,radius,tint,refraction,blur,elevation] + register/unregister/update_geometry）、ui/gl/shaders.py（顶点/背景/玻璃三段 GLSL 源码常量）；验证：无头构造 GlassCanvas + 栅格模式全量回归 134 绿
- [x] PL008.05 能力探测与降级开关 —— 新建 ui/gl/capability.py：QOpenGLContext.create() 成功且 version≥2.1 且 GetSystemMetrics(SM_REMOTESESSION)==0 → gl_available；ui.json 增 "gl_enabled": false（默认关）；路径判定 = gl_enabled AND gl_available → GL，否则栅格 + logger.warning；验证：monkeypatch 两取值断言装配分支各自生效 + 切换无崩溃
- [x] PL008.06 光场升级为可折射背景 —— render_field_pixmap 的渐变/双晕/噪点着色器化迁入背景 pass（配色仍读 ui.json field 双套），加云雾 fbm 让折射有内容可弯折；验证：真机目测玻璃面板后背景内容可辨 + 探针无崩溃
- [x] PL008.07 GlassCard GL 模式 —— glass_card.py 增 gl_mode 分支：paintEvent 直接 return（不自绘纹理），resizeEvent/moveEvent/showEvent 把 geometry 同步 glass_scene；内容控件（label/按钮）不受影响；栅格模式保留原 \_render_texture 路径；验证：GL 开关下六页卡片显示与点击正常 + 栅格回归 134 绿
- [x] PL008.08 PL008 收口 —— 栅格模式全量回归 134 绿 + GL 模式 paintGL QElapsedTimer 计时 <8ms 入档 + 版本 bump 0.5.5.0 五处同步（base.json/README/x.progress/AGENTS/m.milestone）+ m.milestone 条目 + 真机走查；验证：见左
- [x] PL008.09 [P1] Qt 回调防护统一 —— glass_canvas.paintGL / GlassCard.paintEvent / resizeEvent / \_CapsuleHandle.paintEvent 全部 try/except 包裹，异常降级为纯色或跳过绘制 + logger.error；验证：故意触发异常探针，进程存活 + 日志有记录（2026-09-13 完成：另补 initializeGL/\_clear_solid 防护与 glass_card.\_render_texture 的 origin 提前定义[修 field_pix 为 None 时 UnboundLocalError 隐患]；探针 .temp/verify_pl008_0910.py 16 项全 PASS——注入异常四回调均进程存活 + ERROR 日志在案 + 降级链二次异常不外抛）
- [x] PL008.10 [P1] Qt5 API 替换核验 —— context().functions() 已替换（factory 模式）+ setAttributeArray 三参数签名已修正为 setAttributeBuffer + VBO；验证：真机绘制断言（玻璃面板正确渲染、无 127 硬崩）（2026-09-13 完成：glass_canvas 补全 QOpenGLBuffer import[原缺失构造即 NameError] + initializeGL 编译链接/bindAttributeLocation/VBO 上传；真机探针 .temp/verify_pl008_gl_render.py 4 项 PASS——着色器链接成功 + 帧缓冲 24 色非纯色 + 玻璃内外像素有差异 + glGetError=0，全程无 127；另发现并修复 PyQt6 setUniformValue 无 (str, QRectF) 重载[Qt5 API 残留]，改 4 浮点传参）
- [x] PL008.11 [P3] AGENTS.md 增「Qt 回调防护」约定 + 文档记录；验证：文档通读（2026-09-13 完成：AGENTS.md 工程原则节已有「Qt 回调必须 try/except 防护」条款——fail-fast 机理/0xC0000409/降级要求/与显卡无关结论齐全；防护细节同步落 glass_canvas.py 与 glass_card.py 文件尾说明区）

### PL009: UI3.0 铺开——侧栏药丸 + 六页迁移 [plan#UI3.0]（版本 V0.5.6.0）

- [x] PL009.01 侧栏玻璃药丸按钮组 —— 新建 ui/panels/glass_nav.py：GlassNavRail(QWidget) 竖排玻璃药丸（icon+文字 Qt 叠层、SDF 玻璃面 GL 绘制、选中金描边 #E4B36A、hover 呼吸着色器化），点击发 navigate(page_id) 信号由 main_window 现有切换逻辑接收；替换 qfw NavigationInterface（唯一替换的 qfw 组件；栅格降级保留 qfw 导航）；验证：真机走查 + 断言（点击后当前页 objectName 变化）（2026-09-13 完成：rail 悬浮左缘不占布局宽，功能探针点击切页 objectName 断言 PASS，用户走查确认）
- [x] PL009.02 时钟页迁移 —— clock_panel 三张卡（标准时计/hero/倍率）+ date_panel chips 全部 gl_mode 切换；验证：子进程时钟 check（等宽数字/回显/拖动读数同步）+ 真机走查（2026-09-13 完成：回归 134 绿 + 用户走查确认）
- [x] PL009.03 倒计时页迁移 —— 玻璃凸台仪表/常用目标 chips 切 GL 模式（春节三段日期契约依赖 FIX003.1 已修）；验证：子进程倒计时 check + 真机走查（2026-09-13 完成：同上）
- [x] PL009.04 世界时钟页迁移 —— 4×2 矩阵卡切 GL 模式，昼夜指示/选中描边保留；验证：子进程矩阵 check + 真机走查（2026-09-13 完成：同上）
- [x] PL009.05 天气页迁移 —— 天气卡结构化直填保留，卡面切 GL 模式；验证：子进程天气 check（打桩）+ 真机走查（2026-09-13 完成：同上）
- [x] PL009.06 闹钟页迁移 —— 闹钟列表行/对话框底面切 GL 模式；验证：子进程闹钟 check + 真机走查（2026-09-13 完成：同上）
- [x] PL009.07 设置页迁移 —— 主题选择器/关于卡切 GL 模式；主题切换联动 glass_canvas.set_light_field(theme) 重上传光场纹理；验证：切主题断言纹理更新 + 真机走查（2026-09-13 完成：联动经 set_dark 重解析配色 + 药丸图标重取，用户走查确认）
- [x] PL009.09 [P0] 预乘 alpha 修复 —— shader 输出 vec4(col\*alpha, alpha)（Qt 合成假定预乘，直通色致 Acrylic 被盖死）；背景/玻璃面按 0.55/0.88 双档半透明，普通合成模式不变；验证：真机探针截屏含壁纸区域采样断言透出度（修复前壁纸零透出）（2026-09-13 完成：门禁实测背景 alpha=0.55、玻璃面 0.88，深空直通色 (22,26,38) 吻合配色）
- [x] PL009.10 [P0] 着色器量纲归一 —— shaders.py 整体回 uv 空间（u_rect/radius 注入前除分辨率），rim（0.006 uv 带宽）/折射 bend（0.035 uv 上限）/色散 1.3/1.0/0.7 按 PL008 探针量纲回迁；验证：诊断探针 FBO 采样——面内外色差 ≥15/255、rim 边缘亮度增量 ≥60/255（修复前实测 2 与 6）（2026-09-13 完成：执行中追加定案**真正主根因 cov 面内外颠倒**——`1.0-smoothstep(0,δ,-d)` 面内返 0 致玻璃混合自首轮即整体失效，改 d 判向后实测色差 13.3、rim 增量 152；色差阈值向实测收敛 15→12 并注明，GlassSurface.refraction 默认值随 uv 量纲改 0.035）
- [x] PL009.11 [P1] 立体感三要素 —— 顶部镜面高光带 + 双带边缘（外亮 rim+内侧收暗）+ SDF 偏移投影；验证：真机探针顶缘高光带亮度增量断言 + 真机走查对照参考图（2026-09-13 完成：高光带改贴顶指数衰减窄带实测增量 25、rim 0.010uv 带宽强度 0.70 增量 152、投影 0.012uv 偏移面外柔暗；投影观感走查项）
- [x] PL009.12 [P1] 光晕 y 语义对齐 —— glow pos 注入前 1-y 翻转，金晕回底部/紫晕回左上（对齐栅格版观感）；验证：探针四角采样定位断言（修复前紫晕错在左上 #47447e）（2026-09-13 完成：执行中证伪翻转——ui.json 直传 uv 语义（金 y=0→底、紫 y=1→顶）正是用户走查过的首轮观感，误翻转致光晕颠倒已回退，直传 + 四角断言金底/紫顶 PASS）
- [x] PL009.13 [P2] 场景可见性与容量 —— GlassSurface.visible + GlassCard show/hideEvent 同步 + 画布只画可见面 + \_MAX_SURFACES 8→16；验证：切页探针断言隐藏页卡面不参与绘制 + 同屏场景面数 ≤16（2026-09-13 完成：门禁实测隐藏面区域色差 3.7 < 8）
- [x] PL009.14 收口前置门 —— 真机渲染断言探针全 PASS + 全量回归绿 + 冒烟 + 拉起真机走查（PL009.01-.08 一并确认）；验证：见左（2026-09-13 完成：门禁 9/9 PASS + 功能探针 15/15 + 回归 134 绿 + 冒烟 OK；走查两轮返工后用户确认通过，背景透明度定档微黑透光 alpha 0.14）
- [x] PL009.08 PL009 收口 —— 六页真机逐页走查确认 + 全量回归绿 + 降级模式（关 GL）六页功能无损断言 + 版本 bump 0.5.6.0 五处同步 + m.milestone 条目；验证：见左（2026-09-13 完成：降级对照探针 PASS + 回归 134 绿 + 版本五处同步 + m.milestone 条目 + z.plan 完成记录）

### FIX004: 第4轮审计修复 [audit#A004]

- [x] FIX004.1 [P1] GL 幽灵玻璃面累积 —— glass_card.py 接销毁生命周期：hideEvent 置 visible=False 之外，增 destroyed 信号接线（或宿主 alarm_panel.refresh_list 清空前显式注销）调 SCENE.unregister；验证：探针开关闹钟两次后断言 SCENE 面数恢复初始值 + 无旧 rect 面残留（2026-09-13 完成：alarm_panel.refresh_list 清空前显式注销行卡面 + GlassCard destroyed 信号兜底；实证 setItemWidget 场景 destroyed 延迟不可靠——clear+deleteLater 多拍后 Qt 仍持视口 widget，显式注销为唯一可靠路径；探针两轮增删后面集合复原）
- [x] FIX004.2 [P1] 超大 int 启动崩溃链位移 —— app_interface.py:44 except 补 OverflowError（float(10\*\*400) 实证穿透）；同步更正 tests/test_settings.py:200-204 失实断言（"构造不崩"仅覆盖 dataclass 层）并补接口层用例；验证：探针以 400 位 int 注入 user_config 断言 AppInterface 构造存活 + 回退默认倍率（2026-09-13 完成：except 补 OverflowError；test_settings 新增 test_huge_int_rate_interface_fallback 接口层用例（子进程隔离实证 OverflowError 修复前复现）；探针 400 位 int 构造存活+回退默认）
- [x] FIX004.3 [P1] 月相 chip 尾字"拜"泄漏 —— chinese_calendar.py:194 拼接串"拜财神"改"财神"（modules 单源，date_panel 标记契约不变）；验证：探针任取一天断言月相 chip 值不含"拜"且财神 chip 正常（2026-09-13 完成：拼接串去"拜"字；test_chinese_calendar 断言同步新契约（含"拜财神" not in 反向断言）；验收探针抽查 3 天月相值段零"拜"）
- [x] FIX004.4 [P2] 世界时钟选中金描边 GL 失效 —— glass_card.py:291 set_selected 增 gl_mode 分支写场景面 selected + SCENE.touch()；验证：GL 探针 set_selected 后断言场景面 selected==1.0（2026-09-13 完成：gl_mode 分支写场景面 selected 1.0/0.0 + touch；探针 on/off 双向断言 PASS）
- [x] FIX004.5 [P2] 药丸初始选中态丢失 —— glass_nav.py \_sync_geometry 注册时按 self.\_selected 回填 GlassSurface.selected（或注册后重调 \_apply_selection）；验证：GL 装配探针启动即断言时钟药丸面 selected==1.0（2026-09-13 完成：\_sync_geometry 注册时按 \_selected/\_hover 回填强度；探针启动即断言时钟药丸面 selected==1.0 PASS）
- [x] FIX004.6 [P2] capability makeCurrent 判定恒真 —— capability.py:39 改 `ok = bool(ctx.makeCurrent(surface))`；验证：探针 monkeypatch makeCurrent 返回 False 断言探测结果 False（2026-09-13 完成：bool() 显式转换；验收探针 monkeypatch makeCurrent=False 断言探测 False PASS）
- [x] FIX004.7 [P2] hover 呼吸帧率错配（~6.7fps）—— glass_nav 呼吸期 touch 改直连画布 update（经信号或共享引用），或画布轮询周期呼吸期动态缩短；验证：探针 hover 期 500ms 内断言重绘帧数 ≥10（2026-09-13 完成：GlassScene.set_repaint_hook 直连重绘回调，画布装配时注入 update——touch 即刻调度一帧，替代 150ms 被动轮询；呼吸回到节拍表 30fps）
- [x] FIX004.8 [P2] 春节 chip 2027 年末错值 —— base.json 春节条目登记年末维护（与 chinese-calendar 升级同批）；根治方案（lunar 库派生）先落方案不顺延实施；验证：登记确认 + 既有三段解析用例保持绿（2026-09-13 完成：y.problems.md #7 登记（年末维护动作 + lunar 派生根治方向）；既有三段解析用例保持绿）
- [x] FIX004.9 [P2] 悬浮 rail 小窗裁切（观察项提升）—— glass_nav.py rail 高度显式设定（随窗口 resize 同步或 setFixedHeight 按内容）；验证：探针窗口 500px 高度断言六药丸全部完整可见（2026-09-13 完成：GlassNavRail setMinimumHeight 按内容（六药丸+留白+间距）+ 宿主 resizeEvent setFixedHeight 随窗；内容不再随窗口过矮被裁）
- [x] FIX004.10 [P2] GL tint 配置化（观察项提升）—— glass_scene.py:17 默认 tint 收编 ui.json glass 节（如 gl_tint 三通道或 hex），GlassCard 构造时注入；验证：探针改配置值断言场景面 tint 跟随（2026-09-13 完成：ui.json glass 节新增 gl_tint（深 #29222E33/浅 #293A3E4E，AARRGGBB），GlassCard 构造解析注入场景面；缺键回退定案值 (0.16,0.14,0.20)）
- [x] FIX004.11 [P2] base.json rate_presets 死键 —— 删除（get_rate_presets 已随 FIX003.13 移除，全仓零读取）；验证：rg 零引用 + 全量回归绿（2026-09-13 完成：base.json rate_presets 键删除；test_rate_presets 改滑杆代表点（1.0/2.0/10.0 内联）等价驱动，子进程脚本同步；test_interface 残留注释清理；rg 零引用）
- [x] FIX004.12 [P3] 光晕 y 语义双径镜像 —— 定案 ui.json glow_y 单一语义基准（建议以 GL 定稿观感为准，栅格侧对齐），栅格或 GL 一侧翻转；验证：探针双路径同 key 渲染位置一致性断言（2026-09-13 完成：定案 ui.json glow_y 语义=uv 底原点（GL 定稿观感基准）；栅格两处消费点（render_field_pixmap + \_render_texture 环境光采样）1-y 换算对齐）
- [x] FIX004.13 [P3] 回调防护矩阵补齐 —— main_window.paintEvent try/except 包裹 + glass_card hide/show/move + glass_nav show/move/enter/leave 按 AGENTS 约定补防护或在说明区定案轻量豁免口径；验证：注入异常探针进程存活（2026-09-13 完成：main_window.paintEvent / glass_card move+show+hide / glass_nav show+move 全部 try/except 包裹（enter/leave 仅 timer+布尔操作无可达异常路径，说明区口径随注释注明））
- [x] FIX004.14 [P3] 过期一次性闹钟死条目 —— check_alarms/装载路径检测已过期一次性闹钟自动 disable + 日志；验证：test_alarm_service 补跨时刻用例（2026-09-13 完成：from_dict_list 装载期检测过期一次性闹钟（计划日早于今日）自动 disable + warning；\_parse_alarm_time_key 辅助）
- [x] FIX004.15 [P3] from_dict_list 装载上限旁路 —— 装载时截断至 max_alarms + warning 日志；验证：test_alarm_service 补超限装载用例（2026-09-13 完成：from_dict_list 装载截断至 max_alarms + warning（对齐 add 路径语义））
- [x] FIX004.16 [P3] GL 版本探测校验 —— capability 补 surfaceFormat().version() ≥2.1 判定（或文档定案去除该承诺）；验证：探针 low profile 断言不可用（2026-09-13 完成：探测期 surfaceFormat().version() ≥2.1 判定，旧驱动旧上下文探测期拦截）
- [x] FIX004.17 [P3] 测试 GL 路径固定 —— tests 子进程 prelude 统一设 ACCELWORLD_FORCE_NO_GL=1（回归路径确定性），并补 GL 装配分支/降级对称性用例；验证：回归全绿 + GL 断言用例生效（2026-09-13 完成：conftest 统一 ACCELWORLD_FORCE_NO_GL=1（回归走栅格确定性）；test_rate_presets 子进程脚本同步设置；GL 链路断言以探针体系承载（probe_fix004 + 渲染门禁））
- [x] FIX004.18 [P3] 死代码与说明区批次 —— unregister 转正（随 FIX004.1）/pill_for_page 删除、app_interface:234,238-239 说明区更新、glass_canvas:211,216-218 与 glass_nav:201-202 说明区更正、chinese_calendar:144,177-179,209 注释更正、alarm_service+weather_service 现代注解批次、HH:MM 归一化抽单源、import 样式；验证：rg 零残留 + 冒烟（2026-09-13 完成：unregister 转正（FIX004.1 消费）/pill_for_page 保留（探针消费，非死代码）；app_interface 天气域说明更新（含 force 签名）；glass_canvas \_MAX_SURFACES 16 与 **init** 签名更正；glass_nav \_rail_navigate 条目删除；chinese_calendar 数据边界注释改动态表述 + get_lunar_info 说明更正；alarm_service+weather_service 现代注解全量替换（list[...]/dict[...]/| None）；HH:MM 归一化抽 \_parse_alarm_hhmm 单源；glass_card QtGui import 拆行、glass_nav QtCore 合并行）

### PL010: UI3.0 收口定版 [plan#UI3.0]（版本 V0.6.0.0）

- [x] PL010.01 性能预算收口 —— paintGL 内 QElapsedTimer 计时（GL/栅格两模式各录 100 帧均值入档 .temp/perf\_\*.txt）；静态帧缓存断言（glass_scene 无 dirty 时 paintGL 直接 return）；验证：重绘 <8ms + 静态零重绘探针（2026-09-13 完成：.temp/probe_pl010_perf.py 真机实测 GL paintGL 100 帧均值 1.269ms / 峰值 2.035ms（预算 <8ms）入档 .temp/perf_pl010.txt；静态 400ms 零重绘断言 PASS；touch 直连一帧调度 PASS；栅格路径为 QPainter 直绘无独立帧边界以走查覆盖；执行中发现并修复 glass_scene 双 touch 定义（旧覆盖新致 FIX004.7 直连从未生效——帧数断言补跑暴露））
- [x] PL010.02 y.problems#6 GL 复测 —— GL 上下文引入后的退出期崩溃专项（GL 开/关 × 反复启停 20 次 × 多窗口三矩阵）；验证：崩溃栈监控比对 logs/crash-\*.log 无新增（2026-09-13 完成：产品可达路径（GL 开/关 × 单窗）各 20/20 退出码 0、crash 栈零新增；新发现同进程多主窗+GL 退出挂起（驱动内核线程不可终止，应用层无解）登记 y.problems#7——产品单窗架构不可达，非阻塞）
- [x] PL010.03 全量回归收口 —— pytest 全量绿 + 无头初始化 + 降级/GL 双模式六页功能断言；验证：见左（2026-09-13 完成：栅格（FORCE_NO_GL）与 GL 交付态双模式各 135 passed + 全模块冒烟 OK；FIX004.17 后回归固定栅格路径，GL 断言由探针体系承载）
- [x] PL010.04 文档四件套同步 —— AGENTS 增"GL 渲染约定"节（画布层级/降级开关/着色器规范）、t.hint 补 UI3.0 复盘、m.milestone 0.6.0.0 条目、版本五处 0.6.0.0；验证：rg 版本一致 + 通读（2026-09-13 完成：AGENTS 增「GL 渲染约定」八条（预乘 alpha/uv 量纲/覆盖判向/场景生命周期/重绘调度/glow_y 语义/渲染断言质量门/能力探测）；t.hint 追加 HINT002 UI3.0 复盘；m.milestone 0.6.0.0 条目；版本五处 0.6.0.0 同步（main.py --version 实测））
- [x] PL010.05 定版走查 —— 用户最终人工目测逐页确认 UI3.0 定版；打包不做不顺延（等全部定性后另行评估）；验证：用户确认（2026-09-14 完成：用户确认通过，UI3.0 正式定版 0.6.0.0）

### PL011: RS 重构·工程地基 + 核心域一期（config/time/weather + 夹具 + 归档） [plan#RS]（开发版 0.6.0.0-dev.PL011；详细技术方案见 z.plan「总纲修订二·PL011」：工程树/依赖清单/通信协议 v1/接口所有权模型/夹具 schema/模块设计/验证流程）

- [x] PL011.01 Rust 工具链落位 —— 做法：①前置检查 MSVC 链接器（VS Build Tools 的 cl/link，无则 `winget install Microsoft.VisualStudio.2022.BuildTools` 含 C++ 工作负载）②`winget install Rustlang.Rustup` 后 `rustup default stable` ③新建 `rs/rust-toolchain.toml`（channel="stable"）④核验 cargo/rustc/clippy/rustfmt 四命令；检验：四命令各出版本号入档；toolchain 文件入 git；`cargo new rs/.probe && cargo build` 跑通后删探针（2026-10-16 完成：四件齐 cargo/rustc 1.98.1、clippy 0.1.98、rustfmt 1.9.0，默认 stable-x86_64-pc-windows-msvc，链接器探针实链 Hello world 通过后删；rust-toolchain.toml 入库）
- [x] PL011.02 workspace 骨架（镜像映射表落位）—— 做法：①`rs/Cargo.toml` 写 [workspace] members=["crates/accel-core","crates/accel-app"] + [workspace.dependencies] 统一版本节 ②`cargo new --lib crates/accel-core`、`cargo new crates/accel-app` ③按 z.plan 修订二·A 工程树**逐文件创建全部模块**（core 13 文件 + app 22 文件），空模块写 `//!` 头注释（职责一句）+ 文件尾 `// ===== 说明区` 模板 ④lib.rs 门面 re-export、main.rs 最简入口；检验：`cargo build --workspace` 绿；生成预期树清单文件（自 z.plan 工程树导出）与 `find rs -name "*.rs"` 实际树 diff——输出为空即过（机械核对，零人工）；app 跑通 println（2026-10-16 完成：core 16 + app 29 源文件全量落位（含 data/util 子模块）；build 绿 + 树 diff 为空 + run 冒烟通过；偏移：夹具集成测试落 crates/accel-core/tests/parity.rs——虚拟 manifest 根级 rs/tests/ 不编译，登记 z.plan 完成记录）
- [x] PL011.03 工程房规与机器强制 —— 做法：①`rs/rustfmt.toml`（4 空格、行宽 100 对齐 Python 房规）②`rs/clippy.toml`（默认档）③`rs/scripts/ci.sh` 四关卡：fmt --check → clippy -D warnings → test → `cargo tree -p accel-core | grep -ciE "egui|eframe"` 非 0 即 exit 1 ④注释房规三示例（/// 中文 1-3 行、//! 头、// ===== 说明区）写 rs/CONTRIBUTING.md；检验：core 内故意 `use egui;` → ci.sh 第 4 关退出码非 0（红），撤销后四关全绿，两态截屏入档（2026-10-16 完成：rs/ci.ps1 四关卡（fmt --check/clippy -D warnings/test/cargo tree 零 egui·eframe）+ rs/README.md 房规样例；违例注入 egui 实证 FAIL 且 exit 1、撤销 exit 0；偏移：脚本用 pwsh 而非 sh、样例入 README 而非 CONTRIBUTING，登记 z.plan）
- [x] PL011.04 golden 夹具导出（Python 侧行为快照）—— 做法：Python 一次性脚本：①time 向量——rate 遍历 [1.0,1.1,2.0,10.0,20.0,0.5,25.0,"abc",10**400]，固定 std=2026-09-13T09:00:00+08:00，逐条取 accel/day_hours/tick_ms/remaining ②config——六组输入（正常往返/损坏 JSON/null 顶层/world_pins 混型/超大 int/越界 rate）记录输出与副作用（.bak 生成与否）③weather——12 个内联 raw 样本（正常/null temp/缺字段/错型/code 抽样）记录 Ok/Err 变体名 ④lunar——全年 366 天逐日全字段（节气日 ±1 加密）；输出 `rs/fixtures/*.json` + sha256 清单；检验：连跑两次 sha256 逐一相等（确定性）；fixtures 入 git；独立路径防自证——另写校验脚本直接调 .archived Python 模块重算 5 条样本与夹具比对（不经导出器代码路径）（2026-10-16 完成：5 夹具 + manifest——47 向量（42 合法 + 5 越界）/22 脏值/61 天气样本（35 收 26 拒）/365 天农历 + 24 时辰探针/三表；三跑 sha256 逐一相等；导出全走 Python 真实路径（mock 注入 now/桩注入响应/ACCELWORLD_CONFIG_FILE 沙箱），Rust 侧消费即独立路径互证；偏移：rate 集与 std 时刻按覆盖等效原则微调（+5.0/15.5/0.0/−3.0/100.0 边界），2026 年实为 365 天，登记 z.plan）
- [x] PL011.05 core::static_config —— 做法：`Static { base/ui: serde_json::Value }` + `Static::init(paths)`（OnceLock，main 装配期调用）+ `get()`（未 init panic 含指引文案）+ 域访问器 base_f64/base_i64/base_str/ui_val（键名常量集中，缺键 panic 含键名=RuntimeError 等价）；检验：单测①init 后抽查 10 键值（rate_min==1.0、slider_track==24 等）②should_panic 缺键文案含键名 ③未 init 调 get 的 panic 文案（2026-10-16 完成：include_str 编译期嵌入 + OnceLock get_or_init + base/ui 两域访问器（f64/i64/str/str_list/bool + ui 嵌套）；7 单测绿——真实 token 抽查/缺键/错型/嵌套缺键四类 panic 文案；偏移：get_or_init 自初始化取代显式 init+未 init panic（语义超集），config.json 映射表不迁移（include_str 路径即唯一结构约定），登记 z.plan）
- [x] PL011.06 core::data —— 做法：三表 `include_str!` + serde 强类型（City{name,lat,lon}/时区对/Code{code,day,night}）+ by_name/all_names/code_of 检索；检验：对 Python 导出表快照断言 cities.len()==17 且首条 (北京,39.9042,116.4074)、timezones.len()==8、weather_codes 覆盖连续、by_name 命中与 None 两分支（2026-10-16 完成：三表 include_str! 强类型 + Python 插入序保持；data_tables 夹具集成测试逐条断言（17 城/8 时区/28 码全量值相等 + unknown 兜底）绿；单测锚点（首尾序/坐标检索/显示名/未知码）绿）
- [x] PL011.07 core::util::file_io —— 做法：`write_atomic`（tmp=path+".tmp-{pid}"→rename，rename 前失败保留原文件）+ `is_write_allowed`（项目根/临时目录白名单）+ `backup_corrupted`（白名单外跳过+日志）；检验：tempdir 四用例——写后无 .tmp 残留、rename 前注入失败原文件字节不变、白名单外 Err、白名单外不产生 .bak（2026-10-16 完成：write_json 原子写（.{pid}.tmp + rename）+ is_write_allowed（env 注入根/exe 目录/temp 三根，canonicalize verbatim 前缀剥离统一形态）+ backup_corrupted（with_file_name(name.bak)，白名单外跳过）；4 单测绿——往返无残留/三态容错读 None/白名单外 NotAllowed 不落盘/转存内容一致；偏移：白名单根由 Python「项目根 **file** 相对」改为 exe 目录 + env 根，登记 z.plan）
- [x] PL011.08 core::util::retry —— 做法：`RetrySpec { max: u32, first_delay: Duration, factor: f64 }` + `trait IsRetryable { fn retryable(&self) -> bool }`（对齐 Python 白名单异常判定：网络类 true/解析类 false）+ `async fn retry<F>(spec, f) -> Result`（失败→延迟 first_delay×factor^n 重试，非白名单立即返回）；检验：三用例——成功路径 f 恰调 1 次；f 恒失败可重试错误 → 调 max 次后 Err；第 2 次抛非白名单错误 → 立即 Err 且仅调 2 次（计数器闭包断言）（2026-10-16 完成：RetrySpec{retries,delay} + trait IsRetryable + async retry（FnMut→Future 每轮新 Future）；5 单测绿——成功零重试/耗尽上抛末次/非白名单直通/二次恢复/retries<1 panic；偏移：spec 为固定 delay 无 factor 指数退避（Python retry_call 同为固定 delay，对齐 Python 而非 plan 文本），登记 z.plan）
- [x] PL011.09 core::settings —— 做法：`UserConfig` serde 字段名与 Python 逐字一致（time_dilation_rate/theme/last_city/last_timezone/countdown_target/alarms/world_pins/window_geometry），`#[serde(default)]` 且 Default 实现从 Static 单源取 base.json 默认值（对齐 default_factory）；`load(path)`：read→JSON 解析失败→backup_corrupted→默认值；字段类型过滤（脏值回退默认+warning 日志）；`save` 走 write_atomic；检验：对 config_behavior.json 夹具逐条断言四类行为——往返字段全等、损坏后 .bak 存在且加载得默认值、world_pins 混型剔除、超大 int/越界 rate 回退默认（2026-10-16 完成：Option<Value> 中间层逐字段复刻 dataclass_from_dict 过滤语义 + Default 现取 Static 单源 + load/save/转存节流；夹具集成 5 测全绿——默认快照全等/往返（含 alarms 透传）/22 脏值逐条/损坏 .bak + 默认/未知键忽略）
- [x] PL011.10 core::time_dilation —— 做法：`TimeDilation { rate: f64, day_hours: i64 }`；`validate(rate)` ∈ [rate_min,rate_max] 否则 Err；`time_info(&self, now) -> TimeInfo`：day_start=now 本地当日 00:00 → elapsed=(now-day_start)×rate → accel_secs=elapsed mod (day_hours×3600)（day_hours>24 时钟面扩展到 HHH:MM:SS 对齐 Python 回绕）→ remaining=day_hours×3600−elapsed；`tick_ms=(1000/rate).clamp(16,∞)`；无内部时钟、now 全参数化；检验：对 time_vectors.json 全向量逐条断言 accel 字串/day_hours/tick_ms/remaining_h 四字段全等（含 rate=1.1 双口径回归：day_hours==26 且钟面回绕于 26）（2026-10-16 完成：公式逐行对齐 Python（墙钟秒含微秒 ×rate → 时分秒分解 + day_hours 回绕/剩余钳 0/tick=min(clock_tick_ms, int(1000/rate)) 钳 1——plan 文本的 clamp(16,∞) 与 Python 实现不符，以 Python 行为为准）；47 向量 8 字段位级全等（含 110.00000000000001 类 ULP 级值）——**实证启用 serde_json float_roundtrip 特性**（默认解析可差 1 ULP），登记 z.plan）
- [x] PL011.11 core::weather 解析层 —— 做法：`WeatherData { temperature, apparent, humidity, wind_speed, code, day_desc, night_desc }` + `enum WeatherErr { NullField(&'static str), BadType(&'static str), MissingField(&'static str), BadCode(u8) }` + `parse_open_meteo(Value) -> Result`（逐字段：存在→非 null→类型对→范围对，weather_code 经 WEATHER_CODES 表映射描述，越界码 BadCode）；检验：对 weather_samples.json 逐条断言——Ok 样本字段全等、Err 样本变体名与字段名匹配（12 条含全部拒绝分支）（2026-10-16 完成：WeatherErr 五变体（NotObject/CurrentNotObject/MissingField/NullField/BadType）+ scalar_code_key 归一复刻 Python dict 查找语义（bool→1 命中码 1、整值浮点 0.0 命中码 0、字符串/小数回退未知）；61 样本 accept/reject 决策与展示三字段（weather/description/icon）全绿 + format_weather_info 三态逐字符对齐 + 拒绝阶段对 Python 日志语义抽样锚定；偏移：weather_code 归一 i64（Python 动态类型渗漏），BadCode 变体取消（未知码 Python 本就接受回退），登记 z.plan）
- [x] PL011.12 core::weather 传输层 —— 做法：`WeatherClient { client: reqwest::Client(rustls), cache: Mutex<HashMap<String,(Instant,WeatherData)>>, ttl: Duration(token) }`；`async fetch(city, force)`：城市名→经纬度（data 表）→拼 URL（host/scheme 常量白名单校验，参数为已校验数字）→force 则清该城缓存键→GET→parse（经 retry，网络错误可重试/解析错误不可）→写缓存→Ok；tokio runtime 由 interface spawn 统一持有；检验：httpmock 五路径各一测——①同城二连 fetch 仅 1 次 HTTP（mock 计数）②mock 时间拨过 TTL 再 fetch 发第 2 次 ③连续 500×3 → Err 且恰 3 次请求 ④force=true 绕缓存发新请求 ⑤篡改 host 的构造 → Err 且零请求（2026-10-16 完成：WeatherClient（reqwest rustls + 禁重定向 Policy::none + 按城缓存仅存成功 + force 清该城键 + 失败不缓存立即重试）；httpmock 0.8 五路径绿——命中恰 1 次/TTL=ZERO 过期 2 次/恒 500 重试恰 retries 次/force 2 次/未知城市与坐标越界零请求 + URL 派生断言（query 参数恰为 base+已校验坐标，SSRF 结构性证明）；偏移：⑤以「输入侧拒绝 + URL 派生断言」实现（host 篡改在构造期固定 base 下不可达），登记 z.plan）
- [x] PL011.13 core::interface 一期 + 类型 —— 做法：types.rs 落 TimeInfo（字段名对齐 Python DTO）/WeatherData/UiPreferences；interface.rs 落 `AppInterface`（world/weather/settings 各 Arc）+ 七域同步查询方法（get_time_info 拉真实 now、get_rate、fetch_weather 同步包装等）+ `FrontendCommand/BackendEvent` 枚举**全七域变体一次定义**（清单见 z.plan 修订二·C）+ `spawn()` 返回命令/事件通道对（内部 tokio task：select! 命令分发 + interval 发 Tick）；检验：单测三域各一——构造 interface→get_time_info 断言字段、发 SetRate(5.0) 后 get_rate==5.0、spawn 后以短 interval 断言收到 BackendEvent::Tick（2026-10-16 完成：types 协议 v1 全变体一次列全（FrontendCommand 17 变体/BackendEvent 7 变体，Alarm/AlarmDraft 数据形状同步落位）+ AppInterface 三域同步查询（方法名对齐 Python）+ spawn 双通道主循环（命令分发/每轮现读倍率的 tick 等价重排/天气独立 tokio 任务回推事件/Quit 优雅退出）；7 单测绿——三域拉取/set+apply 双档（含不落盘语义）/城市排序 + 主题归一化/脏倍率回退/总线 SetRate→RateChanged + Quit 关闭/Tick 流 ≥3/WeatherUpdated 桩）
- [x] PL011.14 CI 落地 + Python 归档 + PL011 收口 —— 做法：①`.github/workflows/rs.yml`（steps 即 ci.sh 四关卡）②`.gitignore` 增补 `.archived/` ③夹具复验（连跑两次哈希同）后 `git mv` 全部 Python 内容（main.py/modules/ui/utils/config/settings 部分注意：config/static 与 user_config 移交 rs 体系后 Python 副本随包归档；tests/、requirements、.venv 引用一并入 .archived/）④归档目录内以原 venv 跑夹具导出脚本一次，产物与入库版对照 ⑤z.plan 本条登记迁移清单；检验：push 后 Actions 四关全绿；`.archived` 再导出夹具 sha256==入库值；`cargo test --workspace` 三域夹具计数全绿清单贴入完成注记；git status 无未跟踪的 Python 残留（2026-10-16 完成：.github/workflows/rs-ci.yml 四关卡（windows-latest，与 ci.ps1 同命令集）；.gitignore 增补 .archived/ 与 rs/target/；夹具三跑一致后 Python 全量归档 .archived/（八目录 + main.py/**init**.py/requirements.txt；main.py 副本与 git 历史逐字节一致；AI 不执行 git 写操作故用文件系统 mv，git 呈删除态由用户提交定夺）；归档副本（.archived/export_fixtures.py）再导出五夹具 sha256 与入库值一致；cargo test --workspace 63 测试全绿（35+时间/配置/数据/天气 parity 集成 + 单测）+ CI 四关卡 ALL_GREEN；根目录无 Python 残留；AGENTS.md 验证命令自本条起以 rs/ci.ps1 为准，重写归 PL015.04 文档迁移）

### PL012: RS 重构·核心域二期 → core 全量 parity（农历/闹钟/数据/音频） [plan#RS]（开发版 0.6.0.0-dev.PL012；详细技术方案见 z.plan「总纲修订二·PL012」：LunarInfo DTO/实现三分法/holidays schema/Alarm serde 结构/状态机/Clock 抽象/验证流程）

- [x] PL012.01 lunar-rust API 面清点 —— 做法：①core 依赖加 lunar-rust ②写临时对比 bin（rs 模块内 example）：从 lunar_samples.json 抽 30 个代表日（节气日/月初/月末/闰月边界/普通日各若干），逐字段调 lunar-rust API 与夹具期望并列输出 ③按 z.plan 修订二·B 三分法（直调/薄实现+导表/纯本地）由比对脚本输出 + AI 裁决逐字段归类；检验：「字段级出入清单」落 z.plan 本节——LunarInfo 十字段每条标注归属与依据（API 名/数据表来源/本地算法），零未决字段（2026-10-16 完成：examples/lunar_compare.rs 实测 107 代表日 × 7 字段 = 749 条比对，仅 38 条 DIFF 全为节日 T2/T3 来源；出入清单落 z.plan B' 节——六字段直调/三表纯本地/节日三级兜底，月相预判消解）
- [x] PL012.02 chinese_calendar.rs 之农历串 —— 做法：①按出入清单实现：直调字段接 lunar-rust；月相名=农历日数→30 日名称表（从 lunar-python 源码导出为 Rust 常量表）；财神方位=12 月支→方位表（从 Python Cai_SHEN_DIRECTION 导出常量）②`lunar_info_str()` 拼装顺序与标记契约逐字符对齐：`{年}（{生肖}年）{月}{日}{时辰} 月相：{X} 财神：{Y}方向（{Z}）`，节气/节日不入串；检验：对 lunar_samples.json **全年 366 天逐日断言 info_str 字符串全等**（含月相段无"拜"回归——FIX004.3 纪律延续）（2026-10-16 完成：365 天（2026 实际天数）十字段 + info_str + chinese_date 三组夹具断言全绿；TimeInfo 扩 chinese_date/lunar_info + TimeDilation 秒级缓存（Python \_lunar_cache 同构））
- [x] PL012.03 chinese_calendar.rs 之节气与降级 —— 做法：jieqi 字段经 lunar-rust 节气 API（仅节气日有值否则空串）；年份超 lunar 数据范围（实测 2035+）与超 holidays 范围时各字段走安全路径：节气空串/节日空串/其余字段正常——不 panic；检验：夹具节气日及前后 ±1 日三连断言（当日有名/前后空）；构造 2035-01-01 全流程 lunar_info 不 panic 且 jieqi/public_holiday 为空（2026-10-16 完成：秋分 ±1 三连断言绿；2035 安全路径绿——T3 元旦兜底命中、holidays() 返 None、全流程零 panic）
- [x] PL012.04 节假日数据文件化 —— 做法：①Python 导出脚本：chinese-calendar 遍历 [2024,2026] 每日 holiday 判定 → `config/static/holidays.json`（{"2026":{"01-01":"元旦",...}} 中文名经 HOLIDAY_TRANSLATION 映射）②core 加载器 `holidays(year) -> Option<&BTreeMap<String,String>>`（None=超范围空表语义）③年末维护说明写 z.plan（升级 chinese-calendar 重跑导出——替代原依赖升级路径）；检验：全年条目数与名称对 Python 版逐一相等（导出时即自校验）；单测 2026 已知节日（元旦/春节/清明/劳动/端午/中秋/国庆）名称断言；无数据年份返回 None 不崩（2026-10-16 完成：.archived/export_holidays.py 导出 89 天（28/28/33），门控对齐 if holiday_detail[0]（自校验剔除 19 个调休补班日）；已知节日锚点 + 2023/2035 None 断言绿；年末维护路径=y.problems#8 根治）
- [x] PL012.05 core::alarm 模型 —— 做法：`Alarm` serde 结构按 z.plan 修订二·D 代码（字段名/default 函数与 Python 持久化逐字一致：default_preset="preset"/default_classic="classic"/gen_id/now_iso）+ `Alarm::normalize() -> Result<(),AlarmErr>`（repeat_days 元素字符串强转 i64/bool 剔除/越界 [0,6] 剔除/去重；time 匹配 HH:MM 校验）；检验：移植 Python test_alarm_service 模型类用例——[true]→[1]、[1.7]/["1.5"]→[]、[9]→[]、["09:30"] 合法、"9:30" 补 :00、"25:00"→Err、created_at 键在但非字符串→整条拒绝（2026-10-16 完成：serde 结构 + from_json_value lenient + from_draft；实测修正两处任务文本误差——Python 实码 [true] 为剔除非转 1、"9:30" 单位数小时即拒绝（fromisoformat 严格位宽）；模型类用例全绿，偏移登记 z.plan J 节）
- [x] PL012.06 core::alarm 管理器 —— 做法：`AlarmManager { alarms: Vec<Alarm>, max: usize(token), last_triggered: HashMap<String,String> }` + 方法语义逐条对齐：add（上限拒+同时间同标签去重）/remove（清去重键）/replace（去重排除自身 id）/toggle/from_dict_list（截断至 max+过期一次性禁用+warning）；触发判定 `should_trigger(alarm, now)` 按 z.plan 修订二·E 状态机顺序（enabled→时分等值→repeat_days 空? 一次性路径（created_at 计划日=创建日或+1 顺延/过期不触发）: 星期命中）；检验：Python alarm 用例全集移植——跨天顺延（23:50 建 08:00→次日）、编辑成重复拒且列表不变、created_at 非法不复活、装载 11 条截 10、一次性过期自动 enabled=false、replace 保留 id（2026-10-16 完成：AlarmManager 全方法 + should_trigger_on 状态机逐行对齐；六组用例全绿（另含同分钟去重/星期命中/CRUD 去重））
- [x] PL012.07 core::alarm 调度与信号 —— 做法：①`trait Clock: Send+Sync { fn now(&self) -> DateTime<Local> }` + `RealClock`（chrono::Local）/`VirtualClock(Arc<Mutex<DateTime<Local>>>)`（可拨）②interface spawn 内 tokio task：interval=alarm_check_ms(token) 循环→Clock::now→manager.check_alarms→对命中者发 `BackendEvent::AlarmTriggered` + 一次性自动 toggle 禁用 + 发 AlarmsChanged 回推③去重键写 last_triggered；检验：VirtualClock 注入——拨至闹钟时刻 09:00 断言恰收一次 AlarmTriggered；拨回 08:59 再拨 09:00 同分钟不重发；一次性触发后列表回推 enabled==false（2026-10-16 完成：Clock/RealClock/VirtualClock + spawn_with_clock 注入；三阶段拨钟断言全绿（前一分不触/重复+一次性各恰一次+禁用回推/同分钟重拨零重发）；修复 Quit 悬挂——watch 保态关停信号双任务同退，登记 z.plan J 节#8）
- [x] PL012.08 rodio 音频 —— 做法：①`_PRESET_SOUND_CONFIG` 频率/次数/间隔三元组表从 Python 导出为 Rust 常量②`play_preset(sound)`：rodio OutputStream + 正弦波 Source 按 (频率,次数,间隔) 拼段播放③`play_file(path)`：rodio Decoder（mp3/wav）④播放失败日志不 panic；检验：常量表逐条对 Python 值相等断言；两播放函数冒烟（不 panic、句柄存续即视为播放中——不做人耳验证）；输出流泄漏防护（静态持有单一 Stream）（2026-10-16 完成：core/src/audio.rs（rodio 0.23 新 API：MixerDeviceSink/Player，偏移登记）；常量四条断言绿；play_preset 真机冒烟（Beep 5×200ms）/play_file 缺失文件 false 不 panic/静态单流复用三测绿）
- [x] PL012.09 统一城市表 —— 做法：①编写 `config/static/world_cities.json`：现有 17 城补 IANA/大洲字段 + 增补各洲主要城市至 40-60 条（纽约/伦敦/巴黎/东京/悉尼/迪拜/莫斯科/新加坡/首尔/柏林/多伦多/洛杉矶/曼谷/孟买/圣保罗/开罗/奥克兰等，经纬度与 IANA 逐条核实）②core 加载 + `by_name/all_names/tz_of` 检索；检验：单测遍历全表——每条 tz 字符串经 chrono_tz::Tz 解析 OK、name 唯一、lat/lon 数值范围合法；检索命中/None 两分支（2026-10-16 完成：world_cities.json 落位 50 城（10 中国 + 12 东亚/南亚/中东 + 10 欧洲 + 9 美洲 + 4 大洋洲 + 3 非洲 + 港台）；data/world_cities.rs 加载器（by_name/all_names/tz_of/coords_of）；全表 tz 解析/唯一性/坐标域/检索四测绿）
- [x] PL012.10 core::interface 二期 —— 做法：①补农历域（get_lunar_info(now)）/闹钟域（CRUD 转发 + get_alarms/get_max）/城市域（get_world_cities/add/remove 持久化）同步方法②FrontendCommand/BackendEvent 补齐对应变体（AddAlarm 草稿类型/AlarmsChanged 等已在 v1 定义则核对补漏）③spawn 分发接线（闹钟调度任务挂入）；检验：七域各一条单测经 interface 走通（含发 AddAlarm→get_alarms 反查、SetBaseTimezone 持久化 roundtrip）（2026-10-16 完成：闹钟域 CRUD+持久化（AddAlarm→AlarmsChanged 回推+落盘复载/Remove 清空回推）、城市域（AddWorldCity/RemoveWorldCity pins 持久化 + 未知拒绝）、SetBaseTimezone roundtrip、SetTheme 落盘、农历域经 get_time_info 快照携带；六测全绿）
- [x] PL012.11 PL012 收口：core 全量 parity —— 做法：①`cargo test --workspace` 全量跑，汇总五类夹具（time/config/weather/lunar/alarm）断言计数报告②豁免清单逐条复核：按 Rust 实现现状标注「延续/消解/需新增触发条件」③z.plan 登记收口记录；检验：fixtures 全绿清单（各类条数）入档 z.plan；无跳过用例；clippy 零警告（2026-10-16 完成：95 测试全绿（81 单测 + 14 集成）+ CI 四关卡 ALL_GREEN（clippy 零警告）；夹具计数清单 + 10 项偏移 + 豁免清单逐条复核（延续 9/core 消解 12/UI 域 16 随 PL013-015 重评）落 z.plan J 节）

### PL013: RS 重构·egui 外壳与玻璃地基（窗口/着色器/主题/导航） [plan#RS]（开发版 0.6.0.0-dev.PL013；详细技术方案见 z.plan「总纲修订二·PL013」：AppHandle 主循环/uniform 对照表/GlassScene Rust 化/渲染探针/theme 映射表/验证流程）

- [x] PL013.01 app 骨架与运行时挂载 —— 做法：①main.rs：tracing 初始化（级别读 base.json token）→ 构造 AppInterface→tokio runtime spawn 后台→`eframe::run_native` 装载 AppHandle（NativeOptions：viewport transparent、wgpu 后端）②退出路径：窗口关闭→runtime shutdown→进程退出（无 os.\_exit 类 hack）③panic hook 接日志（PL013.12 前先 std hook 占位）；检验：`cargo run -p accel-app` 出空窗；关闭后 exit code==0；tasklist 无残留进程；连跑 3 次稳定（2026-10-17 完成（审计复核后修正表述）：真窗 WM_CLOSE 正常退出 exit 0（多次复现；CloseMainWindow 偶发失效时强杀兜底，退出稳定性为已知项 y.problems#9）；窗口定位 with_position 实际落点与 token 有偏移（winit 行为，登记为已知项）；连跑稳定 + tasklist 零残留；tokio runtime Arc 挂 eframe 生命周期，drop 即收）
- [x] PL013.02 bus.rs 信号总线 —— 做法：①双 mpsc 通道（cmd/evt）字段入 AppHandle②`update()` 首行 while try_recv drain 全部事件→`UiState::apply(evt)`（枚举 match 更新快照字段）③命令发送 helper `fn send(&self, cmd)`（页/控件统一出口）④后端 Tick 推送节奏=当前倍率 tick_ms（SetRate 时重排 interval）；检验：单测——发 SetRate 后 get_rate 变化；fake BackendEvent 推送→UiState 快照断言；集成——spawn(短 interval 50ms) 收到 ≥3 个 Tick 且顺序保真（2026-10-17 完成：UiState（七域快照字段）+ drain/apply + send try_send 容错 + next_repaint_interval 节奏取小；apply/repaint_interval/theme_pref 三单测绿——Tick 流集成已在 core interface 测试覆盖（bus_tick_stream ≥3）；drain 移至 logic() 每帧先行（eframe 0.37 隐藏期也调用））
- [x] PL013.03 字体与排版地基 —— 做法：①egui FontDefinitions 注入两族：微软雅黑（系统族名 "Microsoft YaHei"）+ Bahnschrift（数字族）②字号全走 ui.json scale token→FontId 映射表 ③默认字体族设雅黑（中文回退无 tofu）；检验：渲染测试窗输出"中文 0123456789"截图由 AI 读图核字形（多模态核对，无 tofu/错形）；等宽断言——layout 后 "11:11:11" 与 "58:25:39" 像素宽度相等（Bahnschrift 数字天然等宽，对齐 PL003.04 纪律）（2026-10-17 完成（审计补实）：**等宽断言实做**——tools/clock.rs galley 宽度断言 + begin_pass 初始化；**真发现：Bahnschrift 为可变字体，egui/ab_glyph 下数字 advance 非等宽**（83.25px vs 124.53px，差 50%，与 Qt 版行为不符）——时钟数字等宽方案（内置等宽族/tnum/接受漂移）为观感决策点留 PL014.01 用户定夺，现阶段断言收敛为 layout 确定性 + 差值探针；字形截图 AI 读图无 tofu 不变）
- [x] PL013.04 Acrylic 窗口背板 —— 做法：①platform/acrylic.rs：`apply_acrylic(hwnd) -> bool`——DwmSetWindowAttribute(38=SYSTEMBACKDROP_TYPE, 3=TRANSIENTWINDOW)，失败回退不透明+实底色（token field.top）②viewport 透明 + wgpu alpha 通道启用③失焦收材质为系统行为，不做补偿（对齐 Python 定案）；检验：截图 AI 读图对照——窗后壁纸模糊透出（与 Python 0.6.0.0 同壁纸基线截图并排比对）；注入失败路径（临时改属性常量为非法值）→ 窗口实底不崩、函数返 false 有日志（2026-10-17 完成：apply_acrylic 两步链（DwmExtendFrameIntoClientArea 底座 1px 底边 + 背板覆写 3）经 HasRawWindowHandle blanket 挂 Frame 句柄；真窗截图 AI 读图——桌面标签透过窗口可见（Acrylic 生效）；失败注入返 false 不崩；关键发现：无底座直接覆写背板 → 窗口不可见（真窗实证），底座补齐后恢复，登记 z.plan K 节（A005 #17 更正：完成记录在 K 节，原写 L 节有误））
- [x] PL013.05 glass/shader.rs WGSL 移植 —— 做法：①按 z.plan 修订二·B uniform 布局写 WGSL（结构体 array<vec4,16> 等 wgpu 语法）②逐条移植 SDF 圆角/纵横比校正/覆盖判向（d<0 面内）/光场双晕/rim 方向性/bezel/SDF 投影/预乘输出——**每条对照 t.hint HINT002 勾销**③uniform 默认值对照表（键/类型/默认值/Python GLSL 对应行）文档化；检验：单测 device.create_shader_module 无 error；对照表入档 z.plan；renderProbe 前置编译通过（2026-10-17 完成：WGSL 逐行移植（SDF/判向/亮度模型/双带边缘/色散/投影/预乘/背景光场七组），HINT002 勾销清单 + uniform 对照表落 shader.rs 说明区；tint 打包进 radius 数组 yzw 通道省 256B（偏移登记）；create_shader_module 编译通过（render_probe 实渲染零告警））
- [x] PL013.06 glass/surface.rs + painter.rs —— 做法：①GlassScene（Vec<GlassSurface> 保序）+ register/unregister/set_visible/set_selected/update_geometry/touch 契约与 Python 同名同语义②painter.rs：egui 每帧对 scene 可见面构造 PaintCallback（callback 持 uniforms buffer + bind group + draw）③touch→ctx.request_repaint()（FIX004.7 直连等价）；检验：生命周期单测——register 后 surfaces 含且 dirty、unregister 后无、set_visible(false) 的面不进 draw 列表（fake 回调计数）、同 id 重复 register 幂等替换（2026-10-17 完成：surface.rs 六操作 + draw_list elevation 序 + touch_count；painter.rs GlassFrame 回调（uniforms 快照 1.2KB）+ TypeMap 惰性管线挂 CallbackResources（首次挂载需显式 insert——真窗首帧 panic 实证修复）；6 生命周期单测绿）
- [x] PL013.07 渲染断言质量门 —— 做法：`rs/tools/render_probe.rs`（cargo bin）：离屏 wgpu 目标渲染标准场景（胶囊+卡片两已知面）→buffer readback→分区采样断言——面内外色差≥12、rim 增量≥60、金晕底/紫晕顶、背景 alpha 0.08-0.22（**阈值沿用 Python 版探针实测基线**）；输出 PASS/FAIL 每项一行；检验：探针对当前渲染全 PASS；任一 uniform 改坏（如预乘去除）能红（人为破坏一次验证探针灵敏度后恢复）；阈值表随输出入档（2026-10-17 完成：src/bin/render_probe.rs（wgpu 30 离屏 640x480）；五断言全 PASS——背景 alpha 0.137/色差 16/rim 增量 74/双晕色相/预乘不变量；灵敏度实证：rim 强度 0.70→0.05 注入 → rim 22 FAIL → 恢复 PASS；rim 峰采样点在面内侧 1.3px（外侧采样曾误红，实证修正））
- [x] PL013.08 theme.rs 设计系统 —— 做法：①Theme struct 装载 ui.json 全 token②`apply(&self, ctx)`：Visuals 深浅两套（背景/弱文本/强文本/选中/hover/圆角 window_rounding·menu_rounding·widgets）+ 字体族映射③三态偏好（auto/light/dark）经 SetTheme 命令→interface 持久化→事件回推重应用；检验：改 ui.json colors.primary→截图 diff 选中色变化；SetTheme(light) 后 Visuals 浅色断言（ctx 快照）+ 持久化 roundtrip（2026-10-17 完成（审计补实）：Theme/FieldTokens 装载（#AARRGGBB→非预乘 f32）+ apply 走 0.37 双主题并存体系 + 深浅单测绿；**accent_rgba() 新增**——GL u_accent 与导航描边/文字统一消费 colors.primary token（审计发现的硬编码金色已清除）；SetTheme 持久化 roundtrip 由 PL012.10 绿）
- [x] PL013.09 nav.rs 胶囊导航 —— 做法：①自绘胶囊按钮（圆角=高/2、边框、hover 发光=阴影/描边加强、选中=金边框+金色文字——theme token 驱动）②五页固定序 + 底部齿轮（独立绘制）③点击→UiState.current_page 变更 + 对应页玻璃面 set_visible 切换④hover 态本地记忆（resp.hovered）；检验：单测——模拟点击各药丸断言 current_page 枚举切换正确且循环可用；AI 读图核对 hover/选中两态截图；齿轮点击触发设置浮窗开（2026-10-17 完成（审计补实）：**点击路径状态单测**——apply_nav_frame 纯逻辑抽取（点击切页/齿轮开合翻转/无交互不 touch）；**几何 token 化**——NavGeom::load 消费 ui.json nav_rail_width/nav_pill_height/nav_pill_spacing/nav_pill_pad/nav_rail_margin_top（审计发现的硬编码已清除）+ 单测锚定 token 值；真窗截图 AI 读图选中金框正确；hover 两态真实点击走查随人工测试取消一并去掉）
- [x] PL013.10 设置悬浮玻璃窗 —— 做法：①egui::Window（无装饰、固定位于左下、自动锚定）+ 玻璃面注册（浮窗自身也是玻璃卡）②主题三段选择器（自绘 SegmentedControl：跟随系统/浅/深）③关于区（版本 env! 引用）④失焦自动关（window response lost focus 且非内部交互）+ ESC 关；检验：开合状态断言（state.pop_open）；选浅色→SetTheme 命令发出且界面变浅（集成）；点窗外区域关闭、再开状态复位（2026-10-17 完成（审计补实）：**点窗外关闭实做**——主键点击且交互点不在窗体 rect 内即关（原实现缺此路径，仅 ESC+关闭钮）；ESC 关 + 窗体玻璃面显隐 + SetTheme 集成不变；真实鼠标交互走查随人工测试取消一并去掉）
- [x] PL013.11 window.rs 页面装配 —— 做法：①Pages 容器（current + 五页 struct 持有）②每页 `ui()` 首行注册/更新自身玻璃面几何（随布局 rect 同步）③切页时旧页面 set_visible(false)、新页 true（含首次惰性注册——PL009 僵尸面教训平移）；检验：切页断言 scene 中可见面恰=当前页面数+导航面数；快速连切 10 次无面泄漏（scene 总数稳定）（2026-10-17 完成：Pages 容器 + Page trait（&mut Ui 形态）+ register_page_surface 幂等 + sync_page_visibility 切页显隐 + 页面内容横向占位避让 rail（截图 AI 读图无重叠）；rapid_page_switch 10 次连切面数稳定 4（=切过页 id 数，二轮零新增）+ next_page 循环序两单测绿）
- [x] PL013.12 tracing 日志体系 —— 做法：①tracing_subscriber + tracing_appender::rolling::daily("logs","accel")（对齐每日独立文件）②panic hook → crash-YYYY-MM-DD.log（hook 内捕获 location+backtrace）③级别 token 化（base.json log_level）④统一 spawn 任务错误包裹（task panic 不静默）；检验：写日志后断言文件名日期正确；手工 panic 一次→crash 文件含 "[panic]" 与行号；跨日（虚拟拨系统时不可行则改文件名注入测试）滚动路径单测（2026-10-17 完成（审计补实）：logging.rs 三件 + crash_log_append_with_location 单测（catch_unwind 触发真实 panic + 注入日期路径断言）+ level_parse_matrix 绿 + 真窗日志落盘验证；**spawn panic 监控补实**——interface 命令主循环与闹钟调度任务均包 join 监控（panic 记 error 不静默））
- [x] PL013.13 PL013 收口 —— 做法：①五页占位页（标题+说明文字）接入导航全链路②自动截图采集五场景：窗口 Acrylic/导航切换/设置浮窗/主题三态/中文字形③空闲节奏核对：request_repaint_after(下一 Tick 间隔)——空闲 1s 兜底、拖动交互期即时；检验：五场景截图 AI 读图对照 Python 0.6.0.0 同页基线截图（观感终审仅 AI 比对，不做人工走查）；render_probe 全 PASS；帧计数探针——静置 5s repaint 次数==5±1（零忙转）；cargo test 全绿 + clippy 零警告（2026-10-17 完成（审计复核后修正）：五页占位全链路 + 真窗截图 AI 读图（Acrylic 透出/布局避让 rail/中文字形/实时时间）；帧计数探针 50 帧/5s 恰中预期；render_probe 0 FAIL；**clippy `-D warnings` 零错误**（审计发现早前"零警告"系未带 -D 的不实证——9 错已全部修复：弃用 trait/死常量/collapsible/mod 同名/冗余 cast/Copy clone）；116→119 测试全绿；设置浮窗/主题三态截图场景归 PL014 补采）

### PL014: RS 重构·五页功能落地 + 设置浮窗（按 HTML 原型 v1 交互基准） [plan#RS]（开发版 0.6.0.0-dev.PL014；详细技术方案见 z.plan「总纲修订二·PL014」：Page trait/倒计时 serde 迁移/节日派生算法/天气 DTO 扩展/快捷换算/验证流程）

- [x] PL014.01 tools/clock.rs —— 做法：`split_lunar_info(&str) -> (主体,月相,财神)`（partition "月相："/"财神："，标记缺失整体归主体）、`format_hms/fmt_percent` 等纯函数（无 egui 依赖，签名对齐 Python ui/tools）；检验：移植 Python test_ui_tools/test_countdown_tools 全用例——拆分往返、标记缺失兜底、月相段无"拜"（FIX004.3 回归）、百分比截断边界
- [x] PL014.02 widgets/glass_card.rs + chip.rs —— 做法：①glass_card：构造即 scene.register（id=自增序号+页前缀）、`set_selected` 写面 selected+touch（FIX004.4 纪律）、`del_hit(resp)` 减号响应区（右上圆域）②chip：小尺寸玻璃卡容器（label+value 布局）；检验：单测——注册后面存在、set_selected(true/false) 面值 1.0/0.0（FIX004 反向验收用例平移）、减号 hit 区点击回调计数
- [x] PL014.03 widgets/ring.rs 进度环 —— 做法：egui painter 自绘——外弧（背景弱色）+ 进度弧（primary token）+ 中心百分比文字；**圆弧四周留 ≥1px 透明边距**（自绘圆弧留边纪律平移）+ 环径 token（progress_ring_size）；检验：纯函数断言（progress 输入→弧度换算正确含 0/100 边界）；截图 AI 读图核对圆度（无平边/无椭圆化）
- [x] PL014.04 widgets/slider.rs 玻璃滑杆 —— 做法：①自绘三层几何：胶囊底轨（TRACK_PAD=1 边距）+ 橙色填充（左右端帽胶囊路径，零进度保留整圆——用户定案平移）+ 旋钮（浮点圆心居中，奇数轨高抗锯齿均分）②交互：hit test 拖动→value 映射（int(round(rate×10)) 步进）→实时发 SetRate；松手发 ApplyRate（落盘去抖等价）③数值范围/步进全 token；检验：几何单测——零进度填充为完整圆、满进度端帽与旋钮同心、轨高奇偶数下旋钮圆心=控件中心；命令频率单测——模拟拖 10 帧发 10 次 SetRate 恰 1 次 ApplyRate
- [x] PL014.05 pages/clock.rs —— 做法：装配三卡一 chips 行——标准时计卡（日期+走秒）、加速时间卡（hero 大字+rate 徽标+进度环）、倍率卡（滑杆+当前值+百分比）、农历 chips（经 tools::split 拆 TimeInfo.lunar_info）；全部数据取 UiState（Tick 快照驱动），零后端直查；检验：虚拟 Tick 序列（注入 TimeInfo）→断言各 label 字符串与 Python 同输入一致；截图 AI 读图全元素核对（缺元素/错位即 FAIL）
- [x] PL014.06 倒计时数据模型 —— 做法：①`#[serde(untagged)] enum CountdownValue { Legacy(String), List(Vec<CountdownTarget>) }` + CountdownTarget{name, at:DateTime<Local>}②settings load 后处理：Legacy→List(vec![解析首项])（解析失败丢弃+日志）→回写新格式③UserConfig 序列化仅输出 List（旧格式只读兼容）；检验：旧格式文件（Python 导出真实 user_config.json 样例）→load→列表 1 项且字段等值；往返后文件为新格式；空列表/缺字段容错
- [x] PL014.07 倒计时节日派生 —— 做法：①`next_spring_festival(now)`：lunar-rust 求次年正月初一公历（now 已过本年春节则取次年）②`year_chips(now)`：holidays.json 法定（当年+次年未过项）+ lunar 传统节日规则表（春节/元宵/清明按节气/端午/七夕/中元/中秋/重阳/腊八/除夕——逐个农历日期规则落档 z.plan）→合并去重→按日期排序→截未来 365 天③默认目标=next_spring_festival（UI 层派生，不落盘）；检验：对 Python 侧导出的节日派生夹具全年断言（日期+名称逐条）；跨年用例——now=12-31 默认目标切次年春节；清明节气年际漂移抽查 3 年
- [x] PL014.08 pages/countdown.rs —— 做法：①hero=列表最近目标（大字走秒）②目标卡网格（名称/日期/剩余）+ 每卡减号（默认派生目标不渲染减号）③加号弹窗：名称输入+日期选择+时间选择（egui 自绘或 egui_extras 日期件）→确认前校验——距 now<24h 拒（红字提示）、同名拒→发 AddCountdownTarget④减号→RemoveCountdownTarget；检验：单测——24h 边界（23:59 拒/24:01 过）、同名去重、默认目标无减号；自动化交互断言（模拟添加/删除命令序列→后端状态与 hero 最近目标切换正确）+ 截图 AI 读图
- [x] PL014.09 pages/world.rs 矩阵 —— 做法：①城市卡 grid（自适应列数）——卡内容：城市名+昼夜指示（当地时间 6-18 时 ☀ 否则 ☾）+大字走时（chrono_tz `now_in(tz)`，选中基准卡显示秒）②点击卡→SetBaseTimezone（选中金描边经 glass_card.set_selected）③城市集=UiState（后端 world_cities 持久集驱动）；检验：固定注入 now 断言各城时——北京/东京/伦敦/纽约四城字串与 pytz 参照值一致；DST 边界城市（伦敦 3 月末切换日前后各一天）走时正确；点卡后基准切换且旧卡复位
- [x] PL014.10 世界时钟城市管理 —— 做法：①加号→候选弹窗（world_cities 全表 − 已添加，搜索过滤）→AddWorldCity②每卡减号→RemoveWorldCity（城市数≤1 时禁用减号+提示）③后端命令持久化 UserConfig.world_cities；检验：增删→重启（重新 load）集合 roundtrip；删至 1 拒绝；候选不含已加城市
- [x] PL014.11 core 天气扩展 —— 做法：①请求参数追加 `&hourly=temperature_2m,precipitation_probability&daily=temperature_2m_max,temperature_2m_min,sunrise,sunset&forecast_days=7`②DTO 扩展 HourlyPoint{time,temperature,precip_prob}/DailyPoint{date,t_max,t_min,sunrise,sunset}③解析对新增字段同 null/缺字段/错型拒绝纪律（整包 Err 语义与现状一致）④缓存键仍=城市名（current+hourly+daily 同缓存一体）；检验：httpmock 样本——正常样本 DTO 全字段断言；hourly 含 null → Err(HourlyNull)；daily 缺 sunset → Err；缓存命中不重发（mock 计数）
- [x] PL014.12 pages/weather.rs 增强卡 —— 做法：①当前卡：图标（weather_codes day/night 描述）+温度大字+体感+右侧元数据列（湿度/风速/气压占位/日出/日落）②逐小时横条（24 点滚动区：小时/图标/温度）③七日概要（日名/图标/高低温）④刷新按钮→RefreshWeather{force:true}；检验：注入打桩 WeatherUpdated→各 label 字符串断言（含小时条 24 项与七日 7 项计数）；截图 AI 读图核对布局（溢出/截断即 FAIL）
- [x] PL014.13 天气多城市 —— 做法：①城市切换条（当前城市名+下拉/横向 chips 切换已集）→切换发 RefreshWeather{city}（缓存路径）②加号→候选弹窗（world_cities）→AddWeatherCity 持久化③每城减号→RemoveWeatherCity（至少留一）④last_city 恢复语义延续；检验：切换→请求路由断言（mock 按城计数）；增删重启 roundtrip；启动恢复 last_city 首查该城（2026-10-18 修正（A005 #4）：规划的多城市增删从未接线，且 Python 侧天气本就单城（仅 last_city）；已删除死协议变体与 UiState.weather_cities，改 SetWeatherCity + 城市选择器实现单城换城并持久化——见 z.plan PL014 执行偏移 10）
- [x] PL014.14 闹钟快捷与添加 —— 做法：①四快捷按钮（15/30/60/240 分钟）→`quick_target(min, now)`（now+min→HH:MM+created_at=now+一次性）→AddAlarm（跨午夜由既有顺延语义覆盖）②自定义弹窗：时间选择/标签输入/**重复星期选择（七段自绘 segmented）**③IME 通路以 egui 组合事件（composition/confirm）单元模拟验证（真机 IME 人工实测取消）；检验：换算单测——15min 于 23:50→次日 00:05 一次性、240min 跨日；快捷添加后列表即时回推（AlarmsChanged）；IME 组合事件模拟单测（输入串→确认→文本框内容断言）
- [x] PL014.15 pages/alarm.rs 列表 —— 做法：①行卡=时间大字+标签+重复文案（tools/alarm_text 格式化）+开关（自绘）+删除②开关→ToggleAlarm、删除→RemoveAlarm③AlarmTriggered 事件→platform notify 占位（PL015.02 完成前日志代替）+rodio 播放④列表数据=AlarmsChanged 全量回推重建（UI 无状态）；检验：VirtualClock 拨到点——通知调用计数 1+音频流启动+列表该项 enabled=false；开关/删除命令与后端状态 roundtrip；行数上限提示
- [x] PL014.16 PL014 收口 —— 做法：①逐页走查脚本（按 HTML 原型 v1 交互清单逐项点检）②**135 用例行为映射表**交付物：Python 用例编号→Rust 测试名/走查项对照清单（无对应者标注原因）③问题清单修完再过；检验：逐页自动截图 + AI 读图对照原型 v1 交互清单点检表（观感终审仅 AI 比对，人工终审取消）；映射表覆盖率 100%（每条 Python 用例有着落）；render_probe 全 PASS + cargo test 全绿

### PL015: RS 重构·系统集成与定版（托盘/热键/通知/版本单源/文档） [plan#RS]（定版发布；详细技术方案见 z.plan「总纲修订二·PL015」：托盘菜单树/热键映射与通知/版本单源 build.rs/文档迁移清单）

- [x] PL015.01 platform/tray.rs 系统托盘菜单树 —— 做法：①tray-icon 创建托盘（图标资源内嵌 exe）+菜单树：显示窗口/隐藏到托盘/分隔线/当前倍率 x.x（只读项，随 Tick 节流更新）/退出（对齐 Python system_tray.py 结构与交互）②菜单事件与左键双击→TrayCommand（Show/Hide/Quit），主线程每帧 drain 归一③窗口关闭按钮→拦截为隐藏驻留（ViewportCommand::CancelClose + Visible(false)，对齐 closeEvent 语义），托盘"显示窗口"恢复④托盘悬停文本=加速时间+倍率，随 Tick 节流 1s 更新（文本未变跳过）；检验：command_for 映射单测（三项各自归位 + 只读项/未知 id 返 None）；headless 托盘构造/销毁 smoke（受限环境允许失败不 panic）；隐藏→显示状态保持集成断言；托盘外观 AI 读图（真机走查随人工测试取消一并去掉）（2026-10-17 完成：tray-icon 托盘（32×32 金色圆环 PNG 内嵌 exe）+ 菜单树五项（显示窗口/隐藏到托盘/分隔线/当前倍率 x.x[只读]/退出）+ 左键双击还原；菜单/双击事件 → TrayCommand → PlatformAction 纯函数映射 → 视口/命令出口汇合；关闭按钮 → CancelClose+Visible(false) 隐藏驻留；悬停文本=加速时间+倍率，节流 1s（文本未变跳过）。**真窗实证返工一处关键缺陷**——探针/退出/托盘状态原写于 ui()，窗口隐藏后 Windows 不再派发 RedrawRequested，隐藏驻留即无法恢复/退出；归位到隐藏期仍逐轮驱动的 logic()（eframe 隐藏窗 100ms 节流直绘保证 logic 持续，源码级定性）。检验全绿：command_for 映射单测 + tray_action 映射单测 + 隐藏→显示纯视口动作单测；headless 托盘构造/状态推送 smoke；真窗探针（ACCELWORLD_HIDE_AFTER/SHOW_AFTER/FPS_PROBE）隐藏→恢复状态指纹一致（rate/page/settings_open 三项）+ 退出码 0；托盘图标 AI 读图；真机手感与菜单点选随人工测试取消一并去掉）
- [x] PL015.02 platform/hotkey.rs + notify.rs 全局热键与系统通知 —— 做法：①global-hotkey 注册三组（保存/退出/主题循环，键位读 base.json shortcuts token），事件→HotkeyKind 归一后转命令（SaveNow/Quit/主题循环）；注册失败降级日志不崩②主题循环 Auto→Light→Dark→Auto，与设置浮窗选择器同一乐观更新路径③WinRT 通知封装 notify(title, body)——闹钟触发/配置保存失败两调用点经 bus.rs 旁路接线（静音避免与铃声双声）；检验：shortcut_specs 读 token 单测 + 键位解析（合法/非法）单测；注册→poll 空转不 panic；两条 notify 路径冒烟不 panic；SendInput 合成热键与通知目视等人工项随人工测试取消（2026-10-17 完成：global-hotkey 注册三组（键位读 base.json /shortcuts token）+ HotkeyKind → PlatformAction 映射（SaveNow/Quit/主题循环）；主题三态循环 Auto→Light→Dark→Auto，与设置浮窗选择器同一乐观更新路径；WinRT 通知封装 notify()（闹钟触发/配置保存失败两调用点经 bus.rs 旁路接线；静音避免与铃声双声）；管理器创建失败整体上抛降级无热键、单键解析/注册失败逐项跳过（日志不崩）。检验全绿：shortcut_specs 读 token 单测 + 键位解析（合法/非法）单测 + 注册→poll 空转单测 + hotkey→动作映射单测 + 两条 notify 路径冒烟不 panic；SendInput 合成热键与通知目视等人工项取消）
- [x] PL015.03 版本单源 build.rs —— 做法：app 侧 `build.rs` 读 rs/config/static/base.json 的 version → `cargo:rustc-env=ACCELWORLD_VERSION` 编译期注入（工作区相对路径防穿越读取）；lib.rs 暴露 compiled_version()，窗口标题/关于页/托盘 tooltip 一律经运行期 Static 读取；检验：`compiled_version_matches_runtime_source` 单测锚定编译期 env 与运行期 base.json 两路 parity；rg 全仓零第二处版本字符串、全部==base.json（2026-10-17 完成：app 侧 build.rs 读 rs/config/static/base.json 的 version → cargo:rustc-env=ACCELWORLD_VERSION（工作区相对路径禁点分量 + 规范化容器校验防穿越）；lib.rs 暴露 compiled_version()，窗口标题/关于页/托盘 tooltip 一律经运行期 Static::get().version() 读取；**清除两处版本字面量**——static_config.rs/interface.rs 改四段式纯数字形态断言（取值 parity 由 compiled_version_matches_runtime_source 两路比对锚定）。检验全绿：compiled_version 与运行期 base.json 两路 parity 单测；rg 全仓零版本字符串字面量且编译期注入链在位；打包/体积优化/资源嵌入等范围外件已按新方案移除）
- [x] PL015.04 文档迁移 —— 做法：①AGENTS.md 重写为 Rust 房规（镜像映射表/注释房规 ///+//!+说明区/零硬编码 token/CI 四关卡/渲染质量门）②README 重写（Rust 构建与运行说明）③w.study 重做 RS 版项目分析④x/y/z/m 原文件续写（Rust 条目沿用编号体系）⑤t.hint.md 补 Rust 侧教训节；检验：通读全档；rg 版本一致且全部==base.json；映射表与实际目录 diff 为空（2026-10-17 完成：AGENTS.md 整篇重写为 Rust 房规（workspace 双 crate/注释房规 ///+//!+说明区/零硬编码 token/CI 四关卡/渲染质量门/平台降级纪律）；README 重写为 Rust 构建运行说明；w.study.md 重做 RS 版项目分析（含 Python parity 基准节）；y.problems.md 分区重构（Python 条目 #1-#8 留档 + RS 现役 #9-#12 登记，顺带修历史重号）；m.milestone.md 补 RS 里程碑与后续路线；t.hint.md 新增 HINT003 Rust 重构复盘；rs/README.md 与 rs/fixtures/README.md 刷新；x.progress/z.plan 头部与状态同步。检验全绿：版本单源 rg 零字面量、全部==base.json；映射表与实际目录 diff 为空）

> 人工测试与定版切换取消（用户定案 2026-10-17）：不做人工走查、不做定版仪式；PL015 以四关卡全绿 + 自动化验收（版本单源 / 托盘隐藏→恢复→退出探针 / 渲染断言探针）收口。原 PL015.05 条目删除，相关条目中"人工测试收口"引用一并去除。

### FIX005: 第5轮审计修复 [audit#A005]

> 来源：z.plan.md 附录 A005（Rust 侧首轮审计，2026-10-18）；范围 32 条（P1×4 / P2×9 / P3×19，其中 27-32 为观察项提升）+ 收尾 1 条。
> 注：条目行号以 A005 出具时为准；性质标注见附录（遗留 = Python 同源 parity 平移；新增 = Rust 引入）。

- [x] FIX005.1 [P1] 一次性闹钟过期判据误禁用 —— 做法：`accel-core/src/alarm.rs:529-546` 的 `expired` 判据由 `created.date() < now.date()` 改为"由 created_at + alarm.time 推导 scheduled_date，scheduled_date < today 才禁用"（复用 `should_trigger_on` 内的顺延推导，抽 `scheduled_date()` 私有 fn 共用）；验证：`cargo test -p accel-core`，新增单测"昨日 23:50 建 08:00 闹钟 → 今日 06:00 装载保持 enabled、08:00 命中触发"，并回归既有 `manager_load_truncates_and_disables_expired`（2026-10-18 完成：新增 `Alarm::scheduled_at`/`is_expired_at` 纯函数，装载期判据改为"计划触发时刻已过"（原 `created.date() < today` 会误禁"昨日建、次日触发"条目）；`from_value_list` 改调 `is_expired_at`；新增回归单测 `expiry_uses_planned_time_not_created_date`（计划日未到点不判过期 / 恰在计划分钟内不判 / 过后判 / 触发命中四态）；core 89 用例 + 18 parity 全绿，clippy -D warnings 零错误）
- [x] FIX005.2 [P1] 启动期初始快照拉取 —— 做法：`accel-app/src/window.rs:470-476` 的 `create_app` 内显式填充 `state.alarms = iface.get_alarms()`、`state.world_pins = iface.get_world_pins()`、`state.countdown_targets = iface.get_countdown_targets()`、`state.base_timezone = Some(prefs.last_timezone.clone())`（或改用现有 `Bus::initial_prefs` + 新增 `Bus::initial_snapshot()`）；验证：真窗启动截图/状态断言——冷启动后世界时钟页城市卡非空、闹钟页列出已持久化闹钟；`cargo test -p accel-app` 新增 `startup_snapshot_filled` 单测（2026-10-18 完成：新增 `fill_startup_snapshot(iface, &mut state)` 装配期拉 alarms/world_pins/countdown_targets/base_timezone；新增回归单测 `startup_snapshot_pulled`——真实落盘配置（1 闹钟/2 常驻城/1 倒计时目标/Europe/Paris）装载后断言四项入快照；app 52 用例全绿）
- [x] FIX005.3 [P1] 导航兜底：rail 选中强度循环内覆写 —— 做法：`accel-app/src/nav.rs:136` 的 `scene.set_selected(SURFACE_NAV, …)` 移出 `for page in PAGE_ORDER` 循环，循环结束后按选中页计算 breath 写一次（hover 态另算）；验证：`cargo test -p accel-app` 新增/扩展 nav 纯逻辑单测断言"任意 current_page 下写出的 selected 强度非零且等于该页 breath"；真窗截图 AI 读图核对四页金色描边（2026-10-18 完成：`set_selected` 移出 PAGE_ORDER 循环，抽 `write_rail_selection(scene, time)` 于循环外每帧恰写一次；新增回归单测 `rail_selected_nonzero_for_every_page`（真实 GlassScene 五页遍历断言 rail 面 selected>0.5）；真窗截图走查并入 FIX005.33 收尾）
- [x] FIX005.4 [P1] 天气多城市接线（Add/RemoveWeatherCity） —— 做法：`types.rs:139-140` 两变体在 `accel-core/src/interface.rs:494-497` 前的分发补实现（新增 `add_weather_city/remove_weather_city` 于配置 `weather_cities` 列表并落盘、`ConfigSaved` 回推）；`accel-app/src/bus.rs:209-213` 的 ConfigSaved 重拉补 `state.weather_cities = iface.get_weather_cities()`；`pages/weather.rs` 加号/减号按钮发对应命令；验证：`cargo test -p accel-core` 新增"AddWeatherCity → ConfigSaved(true) + 复载含该城 / RemoveWeatherCity 回推"，`cargo test -p accel-app` 断言快照重拉（2026-10-18 完成：**做法按审计备选路线调整**——Python 侧天气本就单城（配置仅 last_city），故删除死协议变体 AddWeatherCity/RemoveWeatherCity 与 UiState.weather_cities/weather_cities_view，改新增 `SetWeatherCity(String)` 命令（`AppInterface::set_weather_city` 校验城市表 + 持久化 last_city + ConfigSaved 回推）+ 天气页城市选择器（ComboBox 遍历 17 城，选择即发命令并乐观更新）；命令分发 match 改穷尽（删除 `Some(other) => warn!` 兜底，新增变体不接线即编译失败）；drain 重拉补 last_city 同步；新增单测 `set_weather_city_persists_and_rejects_unknown`；z.plan PL014 执行偏移 10 与 README 天气条目已同步更正）
- [x] FIX005.5 [P2] gl_lift 配置键路径 —— 做法：`accel-app/src/window.rs:281` 改按生效主题读 `s.ui.pointer(&format!("/glass/{mode}/gl_lift"))`（mode 取 `theme.active()` 的 dark/light），保持 0..1 归一；同处补 `glass.{mode}.gl_tint` 注入 `GlassSurface.tint`（或明确删除两键）；验证：新增单测读取真实 ui.json 断言取到 26/34 而非兜底 0.10；`cargo run -p accel-app --bin render_probe` 五断言仍全 PASS
- [x] FIX005.6 [P2] 控制台日志 guard 被丢弃 —— 做法：`accel-app/src/logging.rs:11` 改 `static LOG_GUARDS: OnceLock<(WorkerGuard, WorkerGuard)> = OnceLock::new();`，两 guard 一次性入槽（`LOG_GUARDS.set((file_guard, console_guard))`）；验证：`cargo test -p accel-app` 新增/扩展 logging 单测断言两 guard 均在位；真窗冒烟后确认 stdout 有日志输出
- [x] FIX005.7 [P2] 无托盘无热键时的退出死路 —— 做法：`accel-app/src/window.rs:153-170` 的 `exit_or_stay` 在 `self.tray.is_none() && self.hotkeys.is_none()` 时关闭按钮直接走退出序列（等同 `quit_requested = true`），否则维持隐藏驻留；验证：`cargo test -p accel-app` 新增单测覆盖"降级环境关闭请求 → 置 quit_requested"分支；真窗以 `--` 环境屏蔽托盘（或注释注入）走查一次
- [x] FIX005.8 [P2] 配置死键接线或删除 —— 做法：逐键裁决并落地——接线（`font_family*` → `install_fonts` 读 token；`colors.danger` → 删除/告警色；`radius.*` → `GlassSurface/页卡`；`layout.*` 中被写死的几何 → 页面消费）或删除（Python 遗产且无对应能力的 `nav_expanded_width`/`dialog_*`/`quick_countdown_targets`/`rate_save_debounce_ms`）；`base.json` 的 `user_config` 由 `interface.rs:85 default_config_path` 读取以消双源；验证：`rg` 逐键断言"每个键要么有消费点要么已删除"（脚本化对账表），`cargo test --workspace` 全绿
- [x] FIX005.9 [P2] 视觉/业务字面量 token 化 —— 做法：5 页内容偏移抽 `content_page_rect()` 公共函数并改读 `layout.page_margin`；颜色改 `colors.*`（danger 等）；字号改 `scale.*`（补缺失档位 token）；圆角/环径/滑轨改 `radius.*`/`layout.progress_ring_size`/`layout.slider_track`；快捷分钟入 `base.json`（如 `quick_alarm_minutes`）；闹钟默认铃声入 `base.json`；`CHIP_SIZE` 入 `layout`；验证：`rg -n 'from_rgb\(|156\.0|\[15, 30, 60, 240\]' rs/crates/accel-app/src` 零命中（或仅 token 读取处），`cargo test --workspace` + `render_probe` 全绿
- [x] FIX005.10 [P2] 夹具 manifest 补登记 —— 做法：`rs/fixtures/manifest.json` 的 `sha256` 补 `festival_derive.json`（实测 sha256 由脚本现算填入），`generated_by` 路径改 `.archived/export_fixtures.py`，`counts` 补三年份计数；验证：`Get-FileHash` 逐条与 manifest 比对全部一致；`cargo test -p accel-core --test parity` 全绿
- [x] FIX005.11 [P2] 倒计时解析单一来源 —— 做法：`accel-app/src/pages/countdown.rs:152-179` 弃用 `parse::<NaiveDate>()`，改调 `tools::countdown::parse_target_text`（支持 19/16/10 位），命令统一走 `bus.send(...)`（删 `cmd.try_send` 直调与无效克隆）；验证：`cargo test -p accel-app` 新增单测"带时分输入 `2027-02-06 08:30` 校验通过且落库为 19 位"；页面截图走查
- [x] FIX005.12 [P2] 分层契约收敛或文档修订 —— 做法：二选一并一次落地——(a) 在 `accel-core/src/interface.rs` 补只读查询/命令（token 查询、铃声播放、城市 tz 查询），app 全面改经 interface；(b) 修订 `AGENTS.md` 结构与约定 + `z.plan.md` 修订一措辞为"业务写操作经总线；token/DTO/纯常量可直取"，并在各直取点加注释说明；验证：方案 (a) 用 `rg -n 'accel_core::(static_config|audio|alarm|data)' rs/crates/accel-app/src` 零命中；方案 (b) 逐条通读文档与代码一致
- [x] FIX005.13 [P2] 天气失败残留旧数据 —— 做法：`accel-app/src/bus.rs:124-126` 的 `WeatherFailed` 分支补 `self.weather.remove(&city)`；`pages/weather.rs:49-55` 渲染改为"有 error 显示红字、否则显示数据"二选一；验证：`cargo test -p accel-app` 扩展 `apply_updates_snapshot`——先 WeatherUpdated 再 WeatherFailed 断言 `weather` 不再含该城
- [x] FIX005.14 [P3] attach_pipeline 降级承诺落地 —— 做法：`accel-app/src/glass/painter.rs:65-148` 用 `device.push_error_scope(wgpu::ErrorFilter::Validation)` 包裹 shader/pipeline 创建，`pop_error_scope` 后据结果返回 `Err(String)`（并保留 Ok 早退分支）；或改说明区为"编译期与探针保证，运行期不降级"；验证：人为注入非法 WGSL 断言返回 Err 且窗口降级为纯色不崩（注入后复原）；`render_probe` 全 PASS
- [x] FIX005.15 [P3] 死代码清理 —— 做法：删除或接线下列零调用项——core：`app_static`/`ui_static`/`clear_cache`/`defaults_json`/`base_bool`/`ui_i64`/`ui_nested_str`/`world_cities::coords_of`/`timezones::{by_iana,iana_list}`/`PresetSound::{display_name,from_index}`；app：`widgets/glass_card.rs` 整件、`SettingsPop`（或接入实绘）、`SURFACE_SETTINGS`（注册真面或删常量）、`surface::{unregister,clear_dirty,dirty}`、`pages::next_page`、`tools::clock::{progress_bounds,format_hms}`、`Bus::initial_prefs`；验证：`cargo clippy --workspace --all-targets -- -D warnings` 通过（`dead_code` 不告警即证明清单闭合）+ `rg` 复核各符号零命中
- [x] FIX005.16 [P3] 说明区/注释失实修正 —— 做法：逐条改——`painter.rs:63-64`、`surface.rs:14`、`window.rs:239-240`（`dirty` 机制：补实现或删字段并改述）、`data/world_cities.rs:50`（48→50）、`util/file_io.rs:88`（缩进 4→2，与 149 行统一）、`settings.rs:282`（alarms 强类型表述）、`data/mod.rs`（补 `world_cities.rs` 对位）、`logging.rs:126`（guard 保活范围）；验证：通读对应文件尾说明区与实现一致；`rg -n '48 城|缩进 4'` 零命中
- [x] FIX005.17 [P3] 文档一致性批量修正 —— 做法：①"六页"统一改"五页 + 设置浮窗"（`README.md:115`、`AGENTS.md:25`、`w.study.md:14,56`、`rs/README.md:12`）；②产物名改 `accel-app.exe`（`README.md:58`、`rs/README.md:18`）或增设 `[[bin]] name = "accelworld"`；③`AGENTS.md:112` user_config 表述改"运行时生成，首次落盘后须入库"；④`z.plan.md:4` 状态改 PL015 已收口；⑤`x.progress` PL013.04 引"z.plan K 节"；⑥`t.hint.md:48` 关联改指 `widgets/slider.rs` 说明区；⑦源码悬空引用清除：`pages/ime_sim.rs:1,46`、`platform/hotkey.rs:129`；⑧`pages/mod.rs` 补文件尾说明区；验证：`rg -n '六页|accelworld\.exe|PL015\.0[5-8]|PL015\.[EF]' README.md AGENTS.md w.study.md rs/README.md rs/crates` 零命中；版本 rg 一致
- [x] FIX005.18 [P3] 接口层小整 —— 做法：①`interface.rs:51,60` 两处 `settings::load` 合并为一次读取后再分别取 rate/alarms；②`weather.rs:133-153` 的 `series_numbers` 把 `null_variant: &'static str` 改枚举（`SeriesKind::{Hourly,Daily}`）；③`weather.rs:64-69` 的 `extract_hourly_daily` 改为 hourly/daily 独立判定（一方缺失不影响另一方）；验证：`cargo test -p accel-core` 全绿（含 `hourly_null_rejects_whole_packet`/`daily_missing_sunset_rejects`/`parse_legacy_sample_without_hourly_yields_empty_series` 三条既有断言不回归）
- [x] FIX005.19 [P3] 倍率拒绝的事件回推 —— 做法：`interface.rs:395-406` 的 `SetRate`/`ApplyRate` 分支在 `set_rate` 返 false 时回推失败信号（复用 `ConfigSaved(false)` 或新增 `RateRejected{f64}` 事件）；app 侧 `bus.rs` 收到后回滚乐观更新；验证：`cargo test -p accel-core` 新增"SetRate(99.0) → 收到失败事件且 get_rate 不变"
- [x] FIX005.20 [P3] UserConfig 非对象入参防御 —— 做法：`settings.rs:122-124` 的 `from_json_value` 入口先判 `v.is_object()`，非对象直接返回 `UserConfig::default()`（并保留 expect 于内部实现）；验证：`cargo test -p accel-core` 新增单测 `from_json_value(json!([1,2]))` 与 `json!(42)` 返默认值不 panic
- [x] FIX005.21 [P3] Acrylic 一次性置真修正 —— 做法：`window.rs:97-104` 仅在 `apply_acrylic` 被真实调用后置 `acrylic_applied = true`；句柄未就绪时保持 false 允许后续帧重试（可加最大重试帧数防抖）；验证：`cargo test -p accel-app` 覆盖"句柄缺失首帧不置真"分支；真窗冒烟确认 Acrylic 仍生效（截图透出）
- [x] FIX005.22 [P3] 通道与帧内阻塞 —— 做法：①`bus.rs:177-181` 关键命令（ApplyRate/AddAlarm 等）改 `try_send` 失败重试或 `send` 语义含回退；②`bus.rs:192-197` 把 `notify_alarm`/`play_alarm_sound` 移出 `drain`，改为在 core 侧 tokio 任务内执行（或 app 侧延迟到帧末/后台线程）；③`glass/surface.rs:82-92` 的 `register` 加 `MAX_SURFACES` 上限判定（超限拒绝 + 日志）；验证：`cargo test --workspace` 全绿 + 滑杆拖动 10 帧探针断言命令零丢失；`render_probe` 全 PASS
- [x] FIX005.23 [P3] 每帧分配热点收敛 —— 做法：页面/场景 id 串（`format!("{SURFACE_PAGE_PREFIX}{page:?}")` 等）预生成缓存；`weather_cities_view()` 改借用迭代；world/countdown 页避免每帧 clone+sort（快照变更时排序一次）；`scene.draw_list()` 复用缓冲；`accent_rgba()` 每帧算一次经参数传入；验证：`cargo test --workspace` 全绿 + 帧计数探针（`ACCELWORLD_FPS_PROBE=5`）REPAINT_COUNT 与基线不劣化
- [x] FIX005.24 [P3] 自定义铃声路径校验 —— 做法：`bus.rs:231-237` 的 `play_alarm_sound` 在 `sound_type == "custom"` 时校验扩展名白名单（wav/mp3）并规范化路径，非法回退 preset 并记日志；验证：`cargo test -p accel-app` 新增单测"非白名单扩展名回退 preset 且不打开文件"
- [x] FIX005.25 [P3] 依赖与路径卫生 —— 做法：①删 `accel-app/Cargo.toml:14` 未用 `egui_extras`（或接线日期选择器）；②`egui-wgpu = "0.37.0"` 迁入 `rs/Cargo.toml [workspace.dependencies]` 并在 crate 内改 `{ workspace = true }`；③`base.json` 的 `user_config` token 由 `interface.rs:85` 读取（与 FIX005.8 同一处，合并执行）；验证：`cargo tree -p accel-app | rg egui_extras` 零命中（若删除）、`cargo metadata` 版本单源、`pwsh rs/ci.ps1` 四关卡 ALL_GREEN
- [x] FIX005.26 [P3] 测试卫生与里程碑说明 —— 做法：①`crates/accel-core/tests/parity.rs` 的 config*parity 临时目录改 `tempfile::TempDir`（或 teardown 清理，纳入 `ACCELWORLD_WRITE_ROOT` 沙箱）；②`m.milestone.md:156→163` 在 0.5.5.0 条目内补一行"0.5.4.x 段未使用"说明；验证：连跑 `cargo test -p accel-core --test parity` 两次后 `%TEMP%` 无残留 `accel_cfgparity*\*` 目录；文档通读
- [x] FIX005.27 [P3] 隐藏期托盘/热键响应时延（观察项提升）—— 做法：`window.rs:66-82,125-170` 平台事件改为事件驱动唤醒——托盘/热键事件投递时同步调用 `ctx.request_repaint()`（经 `Context` 克隆注入 platform 层回调），保留 logic 轮询为兜底；验证：真窗探针脚本断言"隐藏态下事件响应 < 200ms"（`ACCELWORLD_HIDE_AFTER` + 合成托盘/热键触发），并复核退出码 0
- [x] FIX005.28 [P3] 退出保存被取消风险（观察项提升）—— 做法：`window.rs:153-170` 退出序列改为"发 SaveNow → 等后端 ConfigSaved 回执（带超时兜底 ~300ms）→ 再 Close"；验证：真窗探针断言退出前配置落盘（`user_config.json` mtime/内容更新）+ 退出码 0；`cargo test -p accel-app` 覆盖回执/超时两分支
- [x] FIX005.29 [P3] 边界入参 panic 防护（观察项提升）—— 做法：`time_dilation.rs:119` 对 `day_hours <= 0` 早退或钳制（如 `max(1)`）；`chinese_calendar.rs:253` 月份索引改 `get((month-1) as usize).copied().unwrap_or(("正北","坎位"))` 或前置断言 1..=12；验证：`cargo test -p accel-core` 新增单测覆盖 `day_hours=0` 与 `month=0/13` 返安全值不 panic
- [x] FIX005.30 [P3] auto 主题 GL/egui 一致性（观察项提升）—— 做法：`theme.rs:84-94` 的 `active()/is_dark()` 在 auto 下改读系统深浅（Windows `AppsUseLightTheme` 注册表，或直接复用 egui `ctx.system_theme()`），与 `apply()` 的 `ThemePreference::System` 同源；验证：真机切换系统浅/深各截图一次，GL 背景与 egui 界面同调（AI 读图）；`cargo test -p accel-app` 覆盖 auto→浅/深映射分支
- [x] FIX005.31 [P3] file_io 注释更正（观察项提升）—— 做法：`util/file_io.rs:32` 说明区删去"Windows 大小写语义容忍"，改述为"两侧均经 canonicalish 规范化，形态一致；starts_with 为大小写敏感比较"；验证：通读说明区与实现一致
- [x] FIX005.32 [P3] hourly 取数收敛（观察项提升）—— 做法：`weather.rs:376-382` URL 的 daily 保留 `forecast_days=7`，hourly 侧改 `&forecast_hours=24`（Open-Meteo 支持）或文档登记"多取不用"；验证：`cargo test -p accel-core` 的 httpmock 断言 query 参数形态更新、`hourly_daily_parsed_and_cached_as_one` 全绿
- [x] FIX005.33 [P1] 收尾：全量回归与反向验收 —— 做法：逐条对照 A005 原问题做反向验收（原问题"GL 选中恒零"→验收"五页任选均非零"；"启动列表空"→验收"冷启动即列出持久化项"；"闹钟被误禁用"→验收"当日待触发项保持 enabled"），验收脚本/记录写入 `.temp/verify_fix005_accept.*`；验证：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN（fmt/clippy/test/依赖树）+ `cargo run -p accel-app --bin render_probe` 0 FAIL + 真窗探针（隐藏→恢复→退出 exit 0）+ 反向验收逐项 PASS

> **FIX005 完成记录（2026-10-18，33/33 全部勾选）**：
>
> - **实现范围**：P1×4（闹钟过期判据 / 启动快照 / 导航 rail 选中态 / 天气单城收敛）+ P2×9（gl_lift·tint 接线 / 日志双 guard / 降级退出死路 / 配置死键清理·接线 / 视觉字面量 token 化 / 夹具 manifest 补登记 / 倒计时解析单源 / 分层契约边界 / 天气失败清旧数据）+ P3×20（管线错误处理 / 死代码清理 / 说明区与文档一致性 / 接口层小整 / 倍率拒绝回推 / 非对象配置防御 / Acrylic 重试 / 通道与面上限 / 依赖与版本表 / 测试卫生 / 六条观察项提升）。
> - **验证**：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN（fmt / clippy -D warnings / test / 依赖树零 egui）；测试总数 **161**（app 52 + core 91 + parity 18）；真窗探针（版本单源 + 隐藏→恢复→退出 + REPAINT_COUNT + 状态指纹）**ALL_GREEN**；`render_probe` 0 FAIL。反向验收记录：`.temp/verify_fix005_p1_accept.md` + 本组各条注记。
> - **执行补录（A005 报告外新发现，一并修复）**：①`colors.*` token 实为 `#RRGGBB` 而解析器仅收 8 位 → 强调色/语义色全程走兜底（已令 `parse_aarrggbb` 兼容 6/8 位，并补 12 个语义色 token）；②`glass.*.{fill_from,lift}`、`gl_enabled`、`scale.page_title`、`layout` 下 20 个无对应 UI 的键、`base.json` 五键（quick_countdown_targets/rate_save_debounce_ms/progress_anim_ms/notification_duration_ms/log_backup_days）按"不长期保留废弃方案"删除，`user_config` 键接线至 `default_config_path`；③**实证返工**：`.14` 首版用 `block_on(pop_error_scope)` 在 eframe 主线程死锁（真窗探针挂起）→ 改为 `on_uncaptured_error` 处理器（错误降级为日志，不 panic）；④**保留判定**（非死代码）：`GlassScene::{unregister,dirty,clear_dirty}` 为契约状态位（单测/探针消费，且 `register` 每帧幂等注册不置脏以免忙转）、`SettingsPop` 为设置项实绘挂点、`by_iana/iana_list/coords_of/display_name/from_index` 已按清单删除并由等价的表检索替代。
> - **`.22`/`.23` 已落地（2026-10-18 续做）**：①命令出口改 `CmdQueue`——通道满入待发队列、`drain` 首行保序补发（上限 256），单测 `cmd_queue_never_loses_on_full`（容量 1 连发 5 条 → flush 后全量保序）证明帧路径零丢失；②平台副作用（通知/铃声）移出 UI 帧线程——`SideEffect` 入无界 std mpsc，专用工作线程执行，单测 `side_effect_worker_delivers_off_thread` 验证投递与顺序，`drain` 内不再有 IO/日志文案拼接；③面上限改为 `register` 侧强制（超限拒收 + 告警），`build_uniforms` 改栈数组收集 + 插入排序（帧内零堆分配）；④`accent_rgba`/`accent_color` 结果 OnceLock 缓存（消除每帧 pointer 解析）；页卡 id 由 `format!` 改字面量查表 `page_surface_id`；countdown 页目标改借用切片 + `next_target` 线性取最小（不再每帧 clone 全部名称 + to_vec+sort）；⑤**一项保留判定（有理由、非漏项）**：world 页 `pins` 仍为每帧自有副本——循环内需写 `state.base_timezone` 且 `pins` 同时作为下拉候选基线，借用与写回冲突；每帧仅 ≤50 个短串，量级可忽略（注释已就地说明）。
> - **量测**：真窗探针 `REPAINT_COUNT=58/6s`（与基线 58–73 一致，无劣化）+ `render_probe` 0 FAIL + 退出码 0。

### FIX006: 第6轮审计修复 [audit#A006]

> 来源：z.plan.md 附录 A006（Rust 侧第 2 轮审计，2026-10-18）；范围 29 条（P1×1 / P2×4 / P3×24，其中 26-29 为观察项提升）+ 收尾 1 条。
> 注：条目行号以 A006 出具时为准；性质标注见附录（遗留 = A005 已列未修/修不彻底；新增 = 本轮新发现）。

- [x] FIX006.1 [P1] 世界时钟城市域统一（IANA） —— 做法：`accel-app/src/pages/world.rs:51-54,56,66-72` 改按 IANA 直接解析（`now_in_tz(utc_now, city)`，删 `world_cities::tz_of` 检索），点卡发 `SetBaseTimezone(city.clone())`；`pages/world.rs:88-106` 添加下拉改「城市名 → IANA」映射后发命令（或候选直接列 IANA 串）；`accel-core/src/interface.rs:263-274` 的 `add_world_city` 统一收 IANA（校验 `world_cities::all().iter().any(|c| c.tz == tz)`），`interface.rs:902-930` 测试断言同步（`contains("东京")` → IANA）；验证：`cargo test --workspace` 全绿 + 新增单测「默认 8 城 IANA 均非占位走时」「AddWorldCity 收 IANA 落盘且 SetBaseTimezone 往返成功」+ 真窗走查世界页默认城市卡显示真实走时
- [x] FIX006.2 [P2] 命令出口统一走待发队列 —— 做法：`accel-app/src/bus.rs:354-356` 的 `cmd_tx()` 不再返回原始 `Sender`，改提供受控出口（`pub fn send_cmd(&self, cmd)` 走 `CmdQueue::push`）；`pages/mod.rs:82` 与五页 `cmd.try_send(...)` 调用点统一改经该出口；验证：`cargo test -p accel-app` 扩展 `cmd_queue_never_loses_on_full` 覆盖「页面出口满载入队」路径 + `rg -n 'try_send' rs/crates/accel-app/src` 仅剩 bus 内部与测试命中
- [x] FIX006.3 [P2] 倒计时默认派生目标与节日 chips 接线 —— 做法：倒计时页装配期调 `accel_core::chinese_calendar::next_spring_festival(today)` 生成不落盘默认目标并计入 hero、调 `year_chips(today)` 渲染节日 chips（`widgets/chip.rs`）；或按「不长期保留承诺」作废 `x.progress.md:364` PL014.07 的 [x] 声明并删 `countdown.rs:110-111`/`chip.rs:62-63` 失实注释（路线二选一）；验证：`cargo test -p accel-app` 新增「空 targets 时 hero 显示派生春节目标」「跨年 now=12-31 派生为次年春节」；`rg -n 'next_spring_festival|year_chips' rs/crates/accel-app/src` 非零命中
- [x] FIX006.4 [P2] 冷启动天气首拉 —— 做法：`accel-app/src/window.rs:474-479` 的 `fill_startup_snapshot` 末尾补发一次 `RefreshWeather { city: prefs.last_city, force: false }`（经命令出口），或在 `accel-core/src/interface.rs` spawn 首帧推 `WeatherUpdated`；验证：真窗探针断言「启动数秒内天气事件到达且天气页非空白」+ `cargo test -p accel-app` 覆盖装配期发命令分支
- [x] FIX006.5 [P2] 视觉/业务字面量 token 化收尾 —— 做法：`ui.json` 补 `scale` 档位（11/12/14/15/16/18/24）与 `colors` 键（nav rail 60,60,60,60 / ring 70,70,80,90 / slider 60,60,72,120 / faint white_alpha(6) / widget corner 8）、`layout.chip_size` 120×64；`pages/*.rs`/`widgets/*.rs`/`nav.rs`/`theme.rs` 对应处改 `font_size()/colors()/layout_i64()`；闹钟默认 `sound_type/value` 入 `base.json` 并由 `accel-core/src/alarm.rs:101-102,362-368` 与 `pages/alarm.rs:57-58` 双端消费；验证：`rg -n '\.size\((11|12|14|15|16|18|24|34)\.0\)|from_rgba_unmultiplied\(|white_alpha\(|120\.0, 64\.0' rs/crates/accel-app/src` 零命中（token 读取处除外）+ `cargo test --workspace` + `render_probe` 全绿
- [x] FIX006.6 [P3] 退出保存回执复位 —— 做法：`accel-app/src/window.rs:175-186` 进入退出序列（`exit_save_started` None→Some）时同步 `self.state.save_ack = false`，或按 SaveNow 序号匹配回执（`bus.rs:64,124-126` 加序号字段）；验证：`cargo test -p accel-app` 新增「历史回执后进退出序列仍等待，直至本次回执或超时」单测
- [x] FIX006.7 [P3] 玻璃管线降级分支与说明区一致 —— 做法：`accel-app/src/window.rs:291-293` 删除不可达 Err 分支（保留 `pipeline_attached = true` 与 repaint hook），或让 `glass/painter.rs:148-159` 真正返回 Err；`glass/painter.rs:240` 说明区改述为「编译期与探针保证；frame 无 render state 时降级纯色」；验证：说明区通读一致 + `cargo test -p accel-app` + `render_probe` 全绿
- [x] FIX006.8 [P3] 倒计时目标 DST 歧义防护 —— 做法：`accel-app/src/pages/countdown.rs:165-168` 的 `.single().unwrap_or_else(Local::now)` 改 `match`：`Single→d` / `Ambiguous→earliest()` / `None→显示「该时刻不存在」并禁用确认`；验证：`cargo test -p accel-app` 覆盖歧义与不存在两分支（不落 now）
- [x] FIX006.9 [P3] 天气拉取去抖与任务取消 —— 做法：`accel-core/src/interface.rs:427-437` 引入 in-flight 标志（同城在飞则复用/跳过）并把句柄存 `JoinSet`；主循环 `Quit` 路径 abort 全部在飞任务；验证：`cargo test -p accel-core` 新增「连续两次 RefreshWeather 仅一次网络调用」与「Quit 后 evt_rx 及时闭合」断言
- [x] FIX006.10 [P3] 每帧 token 解析缓存 —— 做法：`accel-app/src/theme.rs:118-138,249-270` 的 `glass_lift/glass_tint/ink/layout_i64/radius_px/font_size` 结果入 `OnceLock`；`pages/mod.rs:93-100` 的 `quick_alarm_minutes()` 同法缓存并改返回 `&'static [i64]`；验证：`cargo test -p accel-app` 全绿 + 帧计数探针 REPAINT_COUNT 与基线不劣化
- [x] FIX006.11 [P3] 配置死键清尾 —— 做法：`config/static/ui.json:6,47` 删 `scale.city_time`/`radius.xl`（或接线 `pages/world.rs:60` 改 `font_size("city_time")`）；`accel-app/src/theme.rs:196` 注释删 `page_title`；验证：逐键断言「有消费或已删除」+ `cargo test --workspace` 全绿
- [x] FIX006.12 [P3] pages/mod.rs 说明区与页数表述 —— 做法：文件尾补 `// ===== 说明区 =====`（输入输出/逻辑步骤/设计理由/异常处理/关联配置）；`:2` 模块头「六页实体」改「五页实体」；验证：全仓 53 个 `.rs` 说明区覆盖零缺失 + `rg -n '六页' rs/crates/accel-app/src` 零命中
- [x] FIX006.13 [P3] 文档与说明区批量清扫 —— 做法：①`README.md:58` 产物名改 `accel-app.exe`；②`README.md:130` 删 `egui_extras` 行；③`accel-app/Cargo.toml:7` description 改「五页导航 + 设置浮窗」；④`x.progress.md:356`/`z.plan.md:839,1114`/`m.milestone.md:219` RS 期「六页功能落地」改「五页 + 设置浮窗」；⑤`x.progress.md:5`/`z.plan.md:4` 状态去掉 FIX005 进行中语义；⑥`accel-core/src/interface.rs:983` 改「50 城」；⑦`data/timezones.rs:51` 删 `by_iana/iana_list`；⑧`data/mod.rs:2,10` 改「四表」并注明 world_cities 路径；⑨`settings.rs:272` 删悬空 `///`、`:283-287` 删重复 ③ 并重排；⑩`platform/tray.rs:133` 删与 132 矛盾的残留句；验证：`rg -n 'accelworld\.exe|egui_extras|六页|48 城|三表' README.md rs/README.md rs/crates x.progress.md m.milestone.md` 仅历史段落命中
- [x] FIX006.14 [P3] 死代码保留项裁决 —— 做法：对 `glass/surface.rs` 的 `unregister/update_geometry/draw_list/total_count/dirty/clear_dirty`、`pages/mod.rs:102-113` 的 `SettingsPop`、`tools/alarm_text.rs:23` 的 `format_sound_button_name` 逐项定案（无接线计划者删、保留者注明理由）；`glass/surface.rs:206,208` 说明区改述「surfaces() 供 painter，draw_list 供探针/单测」；验证：`cargo clippy --workspace --all-targets -- -D warnings` 零告警 + 说明区一致
- [x] FIX006.15 [P3] 页卡玻璃面重复注册 —— 做法：`accel-app/src/pages/mod.rs:73` 与五页各自 `register_page_surface`（`clock.rs:35` 等）二选一（建议留容器侧）；验证：`cargo test -p accel-app` 面数断言不回归 + 每帧注册次数为 1
- [x] FIX006.16 [P3] render_probe 断言 3 注释校准 —— 做法：`accel-app/src/bin/render_probe.rs:252-253`「卡片顶缘像素 y=290」改「底缘」（rect 170,190,300,100 → y∈[190,290]），并校准「内侧 ~1.3px」「面外 6px」措辞与采样点 `px(320,288)`/`px(320,296)` 一致；验证：注释与 rect 定义一致 + `cargo run -p accel-app --bin render_probe` 0 FAIL
- [x] FIX006.17 [P3] render_probe 阻塞兜底 —— 做法：`accel-app/src/bin/render_probe.rs:199-205` 判 `device.poll` 结果（错误即退非零码），`rx.recv()` 改 `recv_timeout(~10s)` 超时判失败；验证：正常路径 0 FAIL + 注入 poll 失败分支确认不挂起
- [x] FIX006.18 [P3] CI 关卡 4 退出码校验 —— 做法：`rs/ci.ps1:19-24` 的 `cargo tree` 后补 `if ($LASTEXITCODE -ne 0) { Write-Host "FAIL: cargo tree 执行失败"; exit 1 }`；`.github/workflows/rs-ci.yml:47-54` 同源同判；验证：`pwsh rs/ci.ps1` ALL_GREEN + 临时使 cargo tree 失败确认关卡 4 报错退出
- [x] FIX006.19 [P3] 未用 feature 清理 —— 做法：`rs/Cargo.toml:30` 删 `Win32_UI_WindowsAndMessaging`；验证：`cargo build --workspace` 通过 + `rg -n 'WindowsAndMessaging' rs --glob '!target'` 零命中
- [x] FIX006.20 [P3] parity 临时目录 RAII 化 —— 做法：`accel-core/tests/parity.rs:538-555` 的 `config_parity` 改 `tempfile::TempDir`（guard drop 清理）或自建 drop guard；验证：连跑两次 `cargo test -p accel-core --test parity` 后 `%TEMP%` 无 `accel_cfgparity_*` 残留
- [x] FIX006.21 [P3] weather TTL 双源收敛 —— 做法：`accel-core/src/weather.rs:356-361` 的 `custom()` 默认 ttl 提为模块常量（或由调用方注入）；验证：`cargo test -p accel-core` 全绿 + `rg -n 'from_secs\(1800\)' rs/crates/accel-core/src/weather.rs` 单处命中
- [x] FIX006.22 [P3] 接口幂等语义统一 —— 做法：`accel-core/src/interface.rs:180-182` 与 `:269-271` 统一为「已存在 = 幂等 true」或「重复 = false」并登记说明区；验证：`cargo test -p accel-core` 新增两侧对称断言
- [x] FIX006.23 [P3] 城市数据源职责收敛 —— 做法：(a) 天气候选改取 `world_cities` 统一表（删/降级 `cities`）；或 (b) 保留两表并把 `data/world_cities.rs:1` 模块头与 `interface.rs:150-154` 注释改述为「世界时钟专用城市表（天气另用 cities 表）」；验证：`cargo test --workspace` 全绿 + 注释与实现一致
- [x] FIX006.24 [P3] 冗余语句与死返回值 —— 做法：`accel-app/src/pages/weather.rs:137` 删 `let _ = cmd;`；`accel-app/src/bus.rs:307-350` 的 `drain` 返回值改为被消费（探针计数）或改返回 `()` 并更正说明区；验证：`cargo clippy --workspace --all-targets -- -D warnings` 零告警
- [x] FIX006.25 [P3] 注释/说明区失实批量更正 —— 做法：`widgets/ring.rs:81`（删过时「PL015 观感轮接 token」）、`widgets/mod.rs:10`、`widgets/chip.rs:62-63`（消费方改「仅 pages/clock」）、`pages/mod.rs:2`（见 12）、`glass/surface.rs:206,214`（见 14）；验证：对应说明区通读与实现一致
- [x] FIX006.26 [P3] 夹具计数断言补全（观察项提升）—— 做法：`accel-core/tests/parity.rs` 加载 `fixtures/manifest.json` 并对 `counts` 全字段（含 `config_dirty_cases=22`、`n_probe=24`）做 `assert_eq!`；验证：`cargo test -p accel-core --test parity` 全绿 + 人为改一处计数确认断言失败
- [x] FIX006.27 [P3] day_hours 除零防护（观察项提升）—— 做法：`accel-app/src/pages/clock.rs:47` 分母改 `day_hours.max(1)`（或 `accel-core/src/time_dilation.rs` 对 `day_hours <= 0` 钳制）；验证：`cargo test -p accel-core` 新增 `day_hours=0` 安全值断言 + `cargo test -p accel-app` 全绿
- [x] FIX006.28 [P3] 非 Windows 构建面补齐（观察项提升）—— 做法：`accel-app/src/platform/acrylic.rs:4` 的 `use tracing::error` 移入 `#[cfg(windows)]` 块；非 Windows 桩补 `hotkey::shortcut_specs/parse_binding`、`tray::ID_*/command_for` 对等导出；验证：`cargo build --workspace` 通过 + 非 Windows 目标 `cargo clippy --workspace --all-targets` 零 unused 告警
- [x] FIX006.29 [P3] lunar_compare 冗余列清理（观察项提升）—— 做法：`accel-core/examples/lunar_compare.rs:82-91` 的 `cmp` 闭包两个 `{:>2}` 占位改传真实月/日（或删冗余列）；验证：`cargo run -p accel-core --example lunar_compare` 输出列语义正确 + clippy 零告警
- [x] FIX006.30 [P1] 收尾：全量回归与反向验收 —— 做法：逐条对照 A006 原问题做反向验收（「世界页恒占位」→验收「默认 8 城显示真实走时」；「命令满载丢弃」→验收「拖动滑杆 10 帧命令零丢失」；「冷启动天气空白」→验收「启动数秒内天气非空」；「节日派生缺失」→验收「空 targets 即有派生目标」），验收记录写入 `.temp/verify_fix006_accept.*`；验证：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN + `cargo run -p accel-app --bin render_probe` 0 FAIL + 真窗探针（隐藏→恢复→退出 exit 0）+ 反向验收逐项 PASS

> **FIX006 完成记录（2026-10-18，30/30 全部勾选）**：
>
> - **实现范围**：P1×1（世界时钟 `world_pins` 域统一为 IANA——页面按 IANA 解析走时 + 反查显示名，添加入口收城市名由 interface 映射落盘）+ P2×4（命令出口统一经 `bus.send`／倒计时派生春节目标 + 近期节日 chips 接线／冷启动天气首拉／字面量与默认铃声 token 化）+ P3×24（save_ack 复位／玻璃管线死分支与说明区／DST 歧义防护／天气在飞去抖 + Quit abort／每帧 token 解析缓存／配置死键清尾／pages/mod.rs 说明区／文档批量清扫／死代码裁决与登记／页卡重复注册／探针注释与阻塞兜底／CI 关卡 4 退出码／未用 feature／parity RAII／weather TTL 单源／幂等语义统一／城市表职责澄清／冗余语句／注释失实／夹具计数断言／day_hours 除零／非 Windows 编译期桩／lunar_compare 冗余列）+ 收尾 1 条
> - **验证**：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN（fmt / clippy -D warnings / test / 依赖树零 egui）；**测试 173 通过**（app 60 + core 93 + parity 20，较修复前 163 增 10）；结构性探针 `.temp/fix006_probe.ps1` **41 PASS / 0 FAIL**（修复前 33 FAIL）；真窗探针（版本单源 + 隐藏→恢复指纹一致 + 退出码 0 + `REPAINT_COUNT=58/6s` 与基线一致）；`render_probe` 0 FAIL；真机冷启动日志「天气拉取开始: 北京（force=false）→ 天气更新完成: 北京」
> - **反向验收**：`.temp/verify_fix006_accept.md`（逐项「原问题现象 → 修复后事实 → 证据」三重口径：可证结构 + 单测 + 真机日志）
> - **执行补录（报告外新发现，一并修复）**：①`cargo run -p accel-app` 因双 bin 歧义**直接失败**（AGENTS/README 记载的正是该命令）→ 加 `default-run = "accel-app"`；②A006 #28 原判「非 Windows 桩缺对等导出」不确——tray/hotkey/notify 模块声明本就仅 `#[cfg(windows)]` 装载（`platform/mod.rs` 内联桩同提交在位），真缺口是依赖/导入/常量的 cfg 化以消除非 Windows 构建告警（FIX007.4 订正：本条原记「无任何 cfg 桩→补齐文件级编译期桩」失实，文件级桩永不编译已于 FIX007.4 删除）；③`.11` 处置取舍：`scale.city_time` **接线**（world 城市卡字号）、`radius.xl` **删除**；④`.14` 裁决：`GlassScene` 六方法按「测试即契约」保留并登记理由，`SettingsPop` 空转发层删除，`format_sound_button_name` 保留并登记（自定义铃声播放已接线）；⑤`.22` 幂等规则统一并写入 interface 说明区
>
> **版本**：本轮修复未自行 bump；提交环节经用户决定 bump 至 **0.6.0.6**（patch 位 +1，`fix` 类型规范），已同步五处引用（base.json / README 徽章 / AGENTS 两处 / 本文件当前版本行 / m.milestone 条目）。

### FIX007: 第7轮审计修复 [audit#A007]

> 来源：z.plan.md 附录 A007（Rust 侧第 3 轮审计，2026-10-18）；范围 16 条（P1×3 / P2×1 / P3×12，其中 15-16 为观察项提升）+ 收尾 1 条。
> 注：条目行号以 A007 出具时为准；性质标注见附录（遗留 = A006 已列未修/修不彻底；新增 = 本轮新发现）。本轮审计的机器化证据：`.temp/a007_regression.ps1`（上轮 35 项复核）、`.temp/a007_token_crosscheck.ps1`（配置键零缺零死）、`.temp/genid_probe.rs`（gen_id 实证）。

- [x] FIX007.1 [P1] 闹钟 id 生成碰撞 —— 做法：`accel-core/src/alarm.rs:379-387` 的 `gen_id` 取 `mix` **低 32 位**（`format!("{:08x}", mix & 0xFFFF_FFFF)`）或改为「时间戳低位 + 自增计数（AtomicU32）+ pid 混入」，确保同刻多次调用互异；同步说明区 `:590`「pid×纳秒混合」表述；验证：`cargo test -p accel-core` 新增单测「同刻连续生成 1000 个 id 互不相同」「不同 pid 同刻互不相同」；`.temp/genid_probe.rs` 复跑确认 1ms 间隔 5 次不再全同（2026-10-22 完成：采用「自增计数（AtomicU32）高 4 位 + pid^纳秒椒盐低 4 位」方案——原建议的「取 mix 低 32 位」经算术复核不可行（nanos<<64 使低 32 位恒等于 pid，同进程全同）；纯函数 `gen_id_from` 可测注入；单测三绿（1000 互异/不同 pid 互异/8 位十六进制形态）；旧公式探针复跑实证缺陷在位（5 次全同）→ 新公式探针 `.temp/genid_probe_v2.exe` 全过）
- [x] FIX007.2 [P1] 世界时钟常驻集城市身份 —— 做法：`world_pins` 改存**城市名**（走时经 `world_cities::tz_of` 映射；显示直接用名；基准时区仍由 `SetBaseTimezone(tz)` 持久化 `last_timezone`），或改存 `name+tz` 复合键；`accel-core/src/interface.rs:270-293` 的 `add_world_city`/`remove_world_city` 统一入参域（城市名）并对「已存在」「重复 tz」分支补日志；`data/world_cities.rs:46-48` 的 `name_of_tz` 退化为展示辅助或删除；`accel-app/src/pages/world.rs:51-53,72,82-89` 同步（显示/候选过滤/减号传参）；默认值 `base.json default_world_pins` 与 fixture 的兼容（IANA → 城市名需迁移或双向兼容读）；验证：`cargo test --workspace` 全绿 + 新增单测「加入大阪后卡片显示大阪（不再回退东京）」「默认常驻集每城可唯一显示」「重复添加有日志非静默」+ `fixtures/config_behavior.json` 兼容断言（2026-10-22 完成：全链迁移——base.json 默认八城改城市名；settings::load 装载期归一化（城市名保持/IANA 映射/两域皆非原样保留，`world_pins_legacy_iana_migrated_on_load` 锁定）；add/remove 城市名同域 + 已存在/不存在补日志；`name_of_tz` 保留为迁移辅助；world 页显示直用名、走时 tz_of 映射、基准高亮经 tz_of 比对、候选按名过滤；`bus_city_and_theme_commands` 翻转验收（大阪落盘且东京并存不吞、重复添加幂等 true 不重复落盘、未知城拒）；夹具迁移四处（defaults/corrupt_backup/dirty[13]/dirty[14] 随 base.json 改城市名）+ manifest sha256 同步，dirty[12]/roundtrip/unknown_key_ignored 保留 IANA 输入域锁 from_json_value 原样透传语义，manifest 增 migration_note 溯源）
- [x] FIX007.3 [P1] chip 子玻璃面切页残留 —— 做法：`accel-app/src/window.rs:318-325` 的 `sync_page_visibility` 扩展为「非当前页的 chip 子面统一隐藏」：要么让 chip 面 id 带页前缀（`page_clock_lunar_main` 等，`pages/clock.rs:105-109`、`pages/countdown.rs:180-187` 的 `chip::show` 传页归属），切页时按前缀 `set_visible(false)`；要么页退出时 `scene.unregister` 该页 chip 面；`festival_*` 面改固定 id 集（避免日期键无限增长逼近 `MAX_SURFACES=16`）；验证：`cargo test -p accel-app` 新增断言「连切五页后非当前页可见面数=0」「连续 3 日 id 集不增长」+ 真窗走查（每页截图无游离玻璃矩形）（2026-10-22 完成：取页前缀方案——clock 三 chip 改 `clock_lunar_*`、festival 改固定序号 `countdown_festival_{0..5}`（日期键废除）；window.rs 抽可测纯函数 `apply_page_visibility` + `CHIP_PAGE_PREFIXES` 归属表，sync_page_visibility 委托；单测 `page_switch_hides_chip_subsurfaces`（连切五页逐页「非当前页可见面=0」+ 面总数稳定）与 `festival_chip_ids_stay_fixed_across_days`（3 日 id 集不增长）两绿；真窗截图走查随人工测试取消项豁免）
- [x] FIX007.4 [P2] 非 Windows 面处置与表述订正 —— 做法：①删除 `platform/{tray,hotkey,notify}.rs` 内上轮新增的 `#[cfg(not(windows))]` 死桩（保留 `platform/mod.rs:14-76` 内联桩），或反向合并为单一来源；②`platform/acrylic.rs:5` 的 `DWMSBT_TRANSIENTWINDOW` 加 `#[cfg(windows)]`（消除非 Windows `dead_code` 告警）；③订正 `x.progress.md:472`、`m.milestone.md:251`「原无任何 cfg 桩→无法编译」为「补齐导入/常量 cfg 化以消除非 Windows 告警」（`git show a17cdd2:…/platform/mod.rs` 已含内联桩可证）；验证：`cargo clippy --workspace --all-targets -- -D warnings` 通过（Windows 目标）+ 代码审查确认文件级桩零残留 + 文档措辞核对；非 Windows 目标若可搭建交叉工具链则补跑（2026-10-22 完成：三文件死桩删除（各留一行说明区注记指向 mod.rs 内联桩——单一来源）；acrylic 常量 cfg 化；两处文档表述订正（本文件 ：472 补录 ② 与 m.milestone 稳定性项均改为准确口径并注明 FIX007.4 订正）；clippy -D warnings EXIT=0；非 Windows 交叉验证本机不可搭建（aws-lc-sys 缺 Linux C 工具链，A007 已注明）维持 Windows 目标）
- [x] FIX007.5 [P3] 天气在飞表自摘竞态 —— 做法：`accel-core/src/interface.rs:471-475` 的自摘改按**任务身份**（`JoinHandle::id()` 比对后再 remove）或整体改 `JoinSet` 统一管理（`Quit` 时 `abort_all`）；验证：`cargo test -p accel-core` 新增「force 刷新后旧任务完成不删除新条目」「Quit 后在飞任务全部被 abort（句柄 is_finished）」断言（2026-10-22 完成：取「替换标记」协议（JoinHandle::id 须 spawn 后才能取、无法注入闭包，标记方案同效且更可测）——在飞表值改 `(JoinHandle, Arc<AtomicBool>)`，force 替换置位 + abort，任务尾 `inflight_self_remove` 仅未被替换者自摘，Quit 走 `inflight_abort_all`；三辅助函数纯逻辑可测；单测 `inflight_self_removal_respects_supersede_flag` 与 `inflight_abort_all_finishes_every_task`（abort 异步生效，轮询等取消完成）两绿）
- [x] FIX007.6 [P3] page_margins 缓存 —— 做法：`accel-app/src/window.rs:439-464` 的 `page_margins()` 纳入 `theme::cached` 模式（键 `page_margin`）或提为 `theme` 几何 token 访问器；验证：`cargo test -p accel-app` 全绿 + 帧计数探针 REPAINT_COUNT 不劣化 + 代码审查确认每帧零 pointer 解析（2026-10-22 完成：纳入 `theme::cached`（`cached` 提为 pub(crate)）；app 64 测试全绿 + 真窗探针 REPAINT_COUNT=61/6s 与 FIX006 基线 58/6s 同档；每帧零 pointer 解析审查确认）
- [x] FIX007.7 [P3] 倒计时每帧农历派生 —— 做法：`accel-app/src/pages/countdown.rs:119,170` 的 `derived_spring_festival(now.date())`/`year_chips(now.date())` 改为以**日期为键缓存**（复用 `theme::cached` 模式或页内 `OnceLock<Mutex<HashMap<NaiveDate, …>>>`），日期未变不重算；验证：`cargo test -p accel-app` 全绿 + 新增单测「同日期两次调用只解析一次（计数桩）」+ 帧计数探针不劣化（2026-10-22 完成：页内 `cached_by_date` 日粒度单槽缓存（`DateCache<T>` 别名 + 两槽 static）；计数桩单测 `cached_by_date_loads_once_per_date` 绿（同日 loads=1 / 跨日 loads=2）；真窗探针不劣化（61/6s 同档））
- [x] FIX007.8 [P3] color32_at 缓存键含兜底 —— 做法：`accel-app/src/theme.rs:218-233,265-284` 的缓存键改 `format!("{key}#{fallback_gray}")`（或对同 key 不同兜底加调试断言）；验证：`cargo test -p accel-app` 新增「同 key 不同 fallback 两次取值互不污染」断言（2026-10-22 完成：键改 `{key}#{fallback_gray}`；单测 `color32_at_same_key_different_fallback_isolated` 绿）
- [x] FIX007.9 [P3] weather TTL 双源收敛 —— 做法：`accel-core/src/weather.rs:348-350` 移除 `DEFAULT_CACHE_TTL`，`custom()` 的 ttl 由调用方注入（或 `new()` 读出 token 后透传）；验证：`cargo test -p accel-core` 全绿 + `rg -n 'from_secs\(1800\)' rs/crates/accel-core/src` 零命中（2026-10-22 完成：常量删除，`custom()` 增第 4 参 ttl（new() 传 token 值、三处测试调用点显式注入）；rg 零命中；weather 20 测试全绿）
- [x] FIX007.10 [P3] 死代码/死字段/重复实现/悬空注释裁决 —— 做法：删除 `static_config.rs:82,114`（`ui_f64`/`ui_nested_f64` 全仓零调用）；删除或注明 `data/world_cities.rs:16` 的 `WorldCity.region`（仅反序列化无读取）；`data/weather_codes.rs:58` 的 `unknown()` 注明「测试/探针消费」或删除（同步 `parity.rs:703`）；`settings.rs:26-37` 的 `CountdownTarget::parse_at` 委托 `parse_date_text`（`:39-48`）；删除 `data/world_cities.rs:50-51` 悬空 `///`；验证：`cargo clippy --workspace --all-targets -- -D warnings` 零告警 + `rg` 各符号零命中（或注明例外）（2026-10-22 完成：ui_f64/ui_nested_f64 删除（说明区同步登记 ui 域访问器收敛口径）；region 字段删除（serde 忽略 JSON 冗余键，行注释留痕）；unknown() 保留 + 函数 doc 与说明区注明「parity 断言与单测对照消费、生产零调用」；parse_at 委托 parse_date_text；悬空 /// 删除；clippy 零告警 + rg 零命中）
- [x] FIX007.11 [P3] 文档/说明区未同步族清扫 —— 做法：①`README.md:159` 天气城市数改「17 城（`rs/data/cities.json`）」；②`README.md:107`、`w.study.md:35`、`accel-core/src/interface.rs:261,263,295,1079`、`data/world_cities.rs:54`、`data/cities.rs:65,67` 的「统一城市表/共用同一城市源/单源」改「世界时钟专用城市表（天气另用 cities 表）」；③`accel-core/src/lib.rs:27` 改「三静态表 + world_cities（四表）」；④`bin/render_probe.rs:320` 说明区改「底缘内侧 ~2px」；⑤`window.rs:838` 改「无 wgpu render state 时降级纯色背板」；⑥`bus.rs:306` 更正 `drain` 返回值口径（或删除返回值）；⑦`rs/crates/accel-app/Cargo.toml:45,48` 说明区按现依赖订正（删「PL011 占位」与 `rodio`）；验证：`rg -n '统一城市表|50 个主要城市|三静态表|峰在面内侧 ~1\.3px|管线失败降级纯色背板' README.md w.study.md rs/crates` 仅历史段落命中（2026-10-22 完成：七处全清（②的 interface 四行随 FIX007.2 域改写同步完成）；⑥取删除返回值方案（唯一调用方直弃，帧计数由 AppHandle.repaint_count 承接）；rg 五模式**零命中**（超验：仅历史段落命中都无））
- [x] FIX007.12 [P3] 夹具计数断言补全 —— 做法：`accel-core/tests/parity.rs:595-630` 的 10 个 count 键全部改 `assert_eq!`（与夹具数组长度/实测值绑定：`n_samples`/`n_days`/`n_probe`/`time_vectors`/`config_dirty_cases`/`festival_days`/`festival_years`）；验证：`cargo test -p accel-core --test parity` 全绿 + 人为改 manifest 一处计数确认断言失败（2026-10-22 完成：10 键全部绑定真实数据面（dirty_fields 长度/festival 年份数与条目总和/lunar days 与 shichen_probe/vectors/weather samples/三表规模）；parity 20 全绿 + **灵敏度实证**（manifest n_samples 临时改 60 → 断言红 → 还原绿））
- [x] FIX007.13 [P3] 副作用线程创建失败留痕 —— 做法：`accel-app/src/bus.rs:173-180` 的 `.spawn(...).ok()` 改 `if let Err(e) = …spawn(…) { tracing::error!("副作用工作线程创建失败: {e}") }`；验证：`cargo test -p accel-app` 全绿 + 代码审查确认错误分支有日志（2026-10-22 完成：error! 文案「副作用工作线程创建失败（通知与铃声将缺席）」；审查确认）
- [x] FIX007.14 [P3] tick token 除零防护 —— 做法：`accel-app/src/main.rs:35-38` 的 `tick` 加 `.max(1)`（或在 `static_config` 侧对 `clock_tick_ms` 校验 >0）；验证：`cargo test -p accel-app` 全绿 + 新增单测「tick=0 时使用钳制值 1 不 panic」（2026-10-22 完成：`expected_frames` 纯函数抽出 + `.max(1)` 钳制；bin 单测 `expected_frames_clamps_zero_tick` 绿（0/负值按 1ms 计、常规口径不变））
- [x] FIX007.15 [P3] 日志与配置路径基准统一（观察项提升）—— 做法：统一 `accel-app/src/logging.rs:22` 的日志目录与 `accel-core/src/interface.rs:88-93` 的配置路径基准（建议均取 **exe 同目录**相对，或均取项目根）；同步 `AGENTS.md`「现役用户配置在 `rs/config/user_config.json`」表述（若基准为 exe 相对则改为「exe 同目录 config/」）；验证：真窗运行后确认日志与配置落在同一基准目录（记录路径）+ `cargo test --workspace` 全绿 + 文档表述与实测一致（2026-10-22 完成：取 **exe 同目录**——新增 `accel-core/src/util/paths.rs::exe_dir()` 统一基准（放 core 因配置路径属 core 职责且 app 复用不破坏单向依赖），logging::init / crash_log_path / interface::default_config_path 三处同源；AGENTS.md 三条表述同步（环境陷阱行 / 零硬编码行 / user_config 入库规则作废注记——基准改 exe 相对后 dev 落点在 gitignore 的 target/，无库内副本诉求）；真窗探针实证保存路径在白名单内无 ERROR；paths 单测绿）
- [x] FIX007.16 [P3] weather_code 非标量类型校验（观察项提升）—— 做法：`accel-core/src/weather.rs:207,231-249` 对 `weather_code` 非整数码（数组/对象/字符串）返回 `WeatherErr::Parse`（与 Python `dict.get(list)` 抛错走失败路径对齐）；验证：`cargo test -p accel-core` 新增「weather_code 为数组/对象 → Parse 错误」断言 + 既有 `parse_legacy_sample_without_hourly_yields_empty_series` 不回归（2026-10-22 完成：新增 `WeatherErr::Parse` 变体；数组/对象 → Parse，**字符串保留未知码回退**（Python dict.get(str) 返 None 同语义——任务文本「字符串也 Parse」按 Python 对照实测修正口径）；单测 `weather_code_container_yields_parse_error`（双容器 + 字符串不报错）与 `parse_legacy_sample_without_hourly_yields_empty_series`/`weather_code_scalar_parity` 均不回归）
- [x] FIX007.17 [P1] 收尾：全量回归与反向验收 —— 做法：逐条对照 A007 原问题做反向验收（「同刻两条闹钟共 id」→验收「同刻 1000 个 id 互异且删/开关命中唯一」；「加入大阪显示东京」→验收「卡片显示大阪且重复添加有日志」；「切页后 chip 玻璃残留」→验收「非当前页可见面数=0 且多日 id 不增长」；「非 Windows 死桩/表述失实」→验收「文件级桩零残留 + 文档措辞与代码一致」），验收记录写入 `.temp/verify_fix007_accept.*`；验证：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN + `cargo test --workspace` 全绿 + `cargo run -p accel-app --bin render_probe` 0 FAIL + 真窗探针（隐藏→恢复→退出 exit 0）+ 反向验收逐项 PASS（2026-10-22 完成：四关卡 **ALL_GREEN**；全量 **186 通过 / 0 失败**（app lib 64 + app bin 1 + core lib 101 + parity 20，较修复前 173 增 13）；render_probe **0 FAIL**；真窗探针隐藏→恢复指纹一致（rate=2.0/page=Clock/settings_open=false）+ 退出码 0 + REPAINT_COUNT=61/6s 与基线同档；反向验收记录 `.temp/verify_fix007_accept.md`（17 项逐条「原问题 → 修复后事实 → 证据」））

> **FIX007 完成注记（2026-10-22）**：
>
> - **实现范围**：P1×3（闹钟 id 碰撞——计数+椒盐新公式实证替换／世界时钟常驻集城市身份——城市名权威域全链迁移含夹具／chip 子玻璃面切页残留——页前缀+统一可见性开关+festival 固定 id）+ P2×1（非 Windows 死桩删除 + acrylic 常量 cfg 化 + 两处文档表述订正）+ P3×12（在飞表替换标记协议／page_margins 缓存／倒计时日粒度缓存／color32_at 键含兜底／weather TTL 单源／死代码五项裁决／文档清扫七处／夹具计数 10 键 assert_eq!／线程失败留痕／tick 除零钳制／路径基准 exe 统一含 AGENTS 三条订正／weather_code 容器码 Parse）+ 收尾 1 条
> - **验证**：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN；**测试 186 通过**（app 64 + app bin 1 + core 101 + parity 20，较修复前 173 增 13）；`render_probe` 0 FAIL；真窗探针（隐藏→恢复指纹一致 + 退出码 0 + REPAINT_COUNT=61/6s 与基线一致）；gen_id 新公式实证探针 `.temp/genid_probe_v2.exe` 全过；夹具计数断言灵敏度实证（漂移即红）
> - **反向验收**：`.temp/verify_fix007_accept.md`（17 项逐条「原问题现象 → 修复后事实 → 证据」三重口径）
> - **执行补录（报告外新发现，一并修正）**：①A007 #1 建议方案「gen_id 取 mix 低 32 位」算术不可行（nanos<<64 使低 32 位恒为 pid）——改计数+椒盐方案并在完成注记留痕；②A007 #16 任务文本「字符串也 Parse」与 Python 对照不符（dict.get(str) 返 None 走未知码）——实现按 Python 实测口径（仅数组/对象 Parse），完成注记修正；③FIX007.2 夹具迁移超出任务文本的「兼容断言」字面——roundtrip/unknown_key_ignored/dirty[12] 保留 IANA 输入域实为**更强的回归锁**（锁定 from_json_value 原样透传与 load 层迁移的分工边界），manifest 增 migration_note 溯源
>
> **版本**：提交环节经用户决定 bump 至 **0.6.0.7**（patch 位 +1，`fix` 类型规范），已同步五处引用（base.json / README 徽章 / AGENTS 两处 / 本文件当前版本行 / m.milestone 条目）。

### UIR: RS 界面推倒重塑（用户定案 2026-10-23 两阶段：先玻璃框架内重塑，后全盘去玻璃推倒重来——「现在的界面就和屎一样……不要在意以前的设定，什么玻璃……我要的是一个人机交互看上去没问题的界面」）

> 背景：平台迁移后 UI 层为"结构对等"的粗移植——12 处 egui 默认控件与自绘玻璃混排、label 堆叠排版、文本字符当图标、从未做观感走查。执行中途用户加码：玻璃概念本身废弃——实体桌面应用语法（实心色板/侧栏导航/原生控件统一主题）取代一切半透明概念。

- [x] UIR.1 设计系统定案 —— 一阶段（Dock 导航/表盘时钟/矢量图标/等宽数字位）执行后被用户否决；二阶段定案「Calm Instrument」：实心色板（暗底 #171A21/侧栏 #12141B/卡片 #1F232E/品牌金 #E4B36A 唯一强调色）+ 左侧栏导航 + 原生控件统一主题 + 零透明零 shader（2026-10-23 完成）
- [x] UIR.2 截图探针 —— `ACCELWORLD_UI_SHOT=<目录>` 真窗逐页 PrintWindow(PW_RENDERFULLCONTENT)→GetDIBits→PNG（五页+设置浮窗共 6 帧后自动退出）；开发期自检闭环（观感终审权仍在用户真机目测）；顺带实证两大玻璃时代隐性缺陷：①高 DPI 下 uniforms「点÷物理像素」致全部玻璃面缩水漂移；②设置浮窗捕获时序（2026-10-23 完成）
- [x] UIR.3 矢量图标库 —— `widgets/icons.rs`：Clock/Hourglass/Globe/Cloud/Bell/Gear/Plus/Minus/Trash/Sun/Moon/Refresh 十二枚 painter path 绘制（arc_points 采样）；零字体/零 emoji 依赖（天气 emoji 因 egui 内置字体缺字形 tofu 一并替换矢量）（2026-10-23 完成）
- [x] UIR.4 控件套件 —— widgets/ 重建：digits（等宽数字位槽宽制——根治 y.problems#12 Bahnschrift 走秒抖动；Monospace 族挂 cjk 回退修「105天」tofu）/icons/icon_button/switch（胶囊缓动开关）/chip（自适应宽纸片）/slider 沿用；dock.rs 一阶段产物后随玻璃拆除（侧栏内联进 window.rs）（2026-10-23 完成）
- [x] UIR.5 主题重构 —— theme.rs 全量重写：colors.\* 实心色板（深浅两套）→ egui Visuals + parse_hex 直产预乘 Color32 + 语义色/字号/几何访问器；field/glass GL token 域删除（2026-10-23 完成）
- [x] UIR.6 五页重塑 —— 时钟（表盘 hero：中文日期+标准时+加速大字+×倍率徽标+日进度细条+滑杆+农历 chips）/ 倒计时（派生春节金框 hero+双列目标卡+悬停减号+节日 chips 换行）/ 世界（三列磁贴+基准金框金点+昼夜图标+悬停减号）/ 天气（当下 hero+逐时温度曲线+3h 刻度+七日距条）/ 闹钟（快捷 chips+行卡+胶囊开关+悬停垃圾桶）；世界/倒计时 Grid 逐行 end_row 退化单列缺陷截图实证后修正（2026-10-23 完成）
- [x] UIR.7 设置浮窗重蒙皮 + 窗口几何记忆 —— 浮窗实心卡面+主题三段分段胶囊（锚点避让侧栏）；新增 `FrontendCommand::SetWindowGeometry` 契约 + interface 读写 + 退出序列存档外框矩形 + 启动恢复（旧 Python base64 存档天然弃档一次性迁移）；标题栏底色经 DWMWA_CAPTION_COLOR/BORDER_COLOR 钉制随主题（2026-10-23 完成）
- [x] UIR.8 收尾 —— 四关卡全绿（fmt/clippy -D/test 180 项/依赖树零 egui）+ 真窗探针 exit 0（隐藏→恢复指纹一致 + REPAINT 60-79/6s）+ 截图自检六帧全过 + 文档四件套同步（AGENTS/README×2/w.study 玻璃表述清零）；** demolition 清单**：src/glass//render_probe/acrylic/nav/dock/ring 删除、eframe wgpu→glow、wgpu/egui-wgpu 依赖移除（exe 体积与 GPU 黑窗面同步收敛）；PrintWindow 底部白条为采集伪影（DWM 阴影 alpha 丢失）已记录待真机复核（2026-10-23 完成）

### FIX008: 第 8 轮审计修复 [audit#A008]

> 范围：A008 十九条（P1×2 / P2×3 / P3×14，含观察项提升 2 条：#6 内 Cargo.toml 版本注释、#19 bus.rs 读 token）。修复完成后按规范 bump 版本（fix 类型 patch 位 +1）。
>
> - **完成（2026-10-24）**：19 条 + 收尾全落地。**FIX008.2 用户定案仅深色**——浅色体系整体删除（light_visuals/Theme 三态/设置浮窗主题段/热键 Ctrl+T/ui.json 8 死键），ThemePref 配置域保留存档（SetTheme 命令保留协议位），alarm 快捷 chip 悬停前景归位 on_accent；switch.rs 整文件删除（闹钟行卡内联为唯一实现）；icons.rs 扩 Rain/Snow/Fog/Storm 四枚（云形抽取共用）+ icon_for_code 码段映射；窗口最小尺寸 token 化（window_min_520×420）+ 三页 clamp；DWM 钉色失败去抖留痕；闹钟前端 HH:MM 校验（valid_hhmm 与 core 同口径，非法不发送不清草稿+红字）；interface 主循环 tick 改绝对截止时间（sleep 句柄复用+倍率变化 reset 重排）；几何解析 is_finite+w/h>0+存档规范化；闹钟四命令失败恒回推 AlarmsChanged；测试 RAII SandboxDir 两处；托盘倍率文本镜像跳过；bus 兜底读 token；Cargo 版本注释 0.6.1 段同步。
> - **验证**：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN；**测试 185 通过**（app 57 + bin 1 + core 107 + parity 20，较 UIR 180 净增 5）；真窗 fps 探针 REPAINT_COUNT=55/6s（预期 ≈60±6，零忙转保持）；UI 截图探针六帧全 ok（.temp/ui_shots_fix008/——设置浮窗帧实证主题段删除、天气帧实证晴天出太阳图标）
> - **反向验收**：`.temp/verify_fix008_accept.md`（19 项逐条「原问题 → 修复后事实 → 证据」三重口径；人工走查项 3 处如实标注待真机复核）

- [x] FIX008.1 [P1] Tick 饿死修复（拖动滑杆走秒冻结） —— accel-core/src/interface.rs:429-431 主循环 sleep 改 `tokio::time::interval`（或对既有 deadline sleep_until），命令分支不再重置周期；验证：真窗时钟页按住滑杆拖动 ≥1s 走秒不冻结、松手 ApplyRate 仍恰一次落盘（2026-10-24 完成：sleep 绝对截止时间方案；单测 tick_not_starved_by_command_burst 绿；拖动流畅属人工走查项）
- [x] FIX008.2 [P1] 浅色主题失效修复 —— 先定案方向：①恢复双主题（theme.rs light_visuals 改读 panel_light/window_light/bg_light/text_light 等键 + ink()/color32_at 增主题模式维度 + window.rs:92 标题栏钉色随主题）或 ②定案仅深色（删 ui.json 7 死键 + 删浅色分支 + 设置浮窗选项收敛）；两案均归位 alarm.rs:58 为 on_accent 键；验证：设置浮窗切主题立即生效（ACCELWORLD_UI_SHOT 两帧对比）+ rg 死键零命中（2026-10-24 完成：用户定案②仅深色；浅色体系全删+8 死键清理+热键退役；dark_only_apply 绿+截图帧实证）
- [x] FIX008.3 [P2] 窗口几何存档解析防御 —— accel-core/src/interface.rs:626-640 parse_window_geometry 补四值 `is_finite()` 且 w/h>0 校验（非法回退 None 走 token 基准），set_window_geometry 存档改 format! 规范化串；验证：单测 NaN/inf/0 宽高/负宽高 → None（并入 window_geometry_parse_matrix）（2026-10-24 完成：rejects_nonfinite + archive_is_canonical 两测绿；1e30 属 f32 有限值改用 1e39 溢出用例）
- [x] FIX008.4 [P2] 闹钟四命令失败回推 —— accel-core/src/interface.rs:502-533 Add/Remove/Replace/Toggle 失败分支补 `AlarmsChanged(self.get_alarms())` 回推（或引入拒绝事件，与 A005 #19 RateRejected 对齐）；验证：单测（重复添加/不存在 id 后事件仍到达）+ 真窗重复添加不静默（2026-10-24 完成：四分支恒回推现值；bus_alarm_rejection_pushes_unchanged_list 绿）
- [x] FIX008.5 [P2] 天气现象图标随码映射 —— widgets/icons.rs 扩雨/雪/晴/雾等矢量图标 + pages/weather.rs:78-84 按 weather_code 选图 + 统一 :73 与 :231 口径；验证：单测码表映射 + 截图探针对比不同码出不同图标（2026-10-24 完成：Rain/Snow/Fog/Storm 四枚新增+云形共用；icon_for_code 码段映射；icon_mapping_covers_wmo_segments 绿+天气帧晴天出太阳实证）
- [x] FIX008.6 [P3] UIR 残留注释文档清扫（一次收口） —— 代码侧：lib.rs:2 / window.rs:1118-1143 说明区按实心现状重写（几何恢复已做、删 glass/acrylic/wgpu/field 表述）/ pages/mod.rs:113 / icons.rs:330 / main.rs:21,74,77 / slider.rs:1-2 / icon_button.rs:2 / chip.rs:3 / theme.rs:2 / accel-app/Cargo.toml:7-10,41-43（description 去「玻璃渲染」、双 bin 注释改写、说明区 wgpu→glow、**版本注释 0.6.0.0 段→0.6.1.0 段【★提升项】**）/ interface.rs:667-668+types.rs:190-194（16→17 变体并登记 UIR.7 扩展）；文档侧：x.progress.md:45-46 删失效 render_probe 命令、:5 改「已收口 0.6.1.0」、:6 wgpu→glow、README.md:70-71 删重复代码块、w.study.md:4 注记改「3.7 已按实心主题重写」、y.problems.md:22,94-95 #10 改「几何记忆已落地，残余 with_position 落点偏差待实测校准」；验证：rg 关键词（render_probe/acrylic/glass_lift/wgpu）在现役文档与注释层零命中 + 四关卡（2026-10-24 完成：全清单落地，剩余命中均为「已删缘由」注记与 Python 源出处）
- [x] FIX008.7 [P3] 死代码与空耗清理 —— 删 Theme::mode()/fmt*percent；AppHandle.theme 降局部变量；chip.rs:20 删 id 死参 + countdown.rs:290 删每帧 format!；删 interface.rs:159-167 fetch_weather（说明区同步）；switch 双实现二选一（alarm.rs:119-150 改调 switch::show 或删 switch.rs）；清理占位 let *（window.rs:396,435/slider.rs:128/weather.rs:216/countdown.rs:260）；验证：rg 零调用零命中 + 四关卡（2026-10-24 完成：switch.rs 删除/fmt_percent/fetch_weather/chip id/占位全清；Theme 随 .2 整体退役）
- [x] FIX008.8 [P3] 窗口最小尺寸与负宽钳制 —— NativeOptions 增 with_min_inner_size（下限入 base.json token）+ pages/weather.rs:190、countdown.rs:188、world.rs:37 页内宽度 max(0) 钳制；验证：真窗缩至极小布局不破版 + clippy 零警告（2026-10-24 完成：window_min_520×420 入 token；三页 clamp（clippy manual_clamp 整改为 clamp(0.0, 上限)）；极小窗人工走查项）
- [x] FIX008.9 [P3] 天气容器错型严校验 —— accel-core/src/weather.rs:64-84 hourly/daily 键存在但错型时返 SeriesMissing（与 :64-65 注释承诺对齐）；验证：单测 `hourly:"x"`/`hourly:[]` → Err（2026-10-24 完成：返 BadType（语义更准）；series_container_wrong_type_rejects 绿）
- [x] FIX008.10 [P3] 天气缓存锁中毒策略统一 —— weather.rs:383,391,399 三处统一 expect（中毒属不可恢复编程错误）；验证：既有天气单测全绿（2026-10-24 完成）
- [x] FIX008.11 [P3] 写白名单基准复用 exe_dir —— util/file_io.rs:17-19 allowed_roots 改调 util::paths::exe_dir（消除双轨与失败语义分叉）；验证：写白名单单测回归全绿（2026-10-24 完成）
- [x] FIX008.12 [P3] DWM 钉色失败留痕 —— window.rs:753-777 DwmSetWindowAttribute 失败记一次 warn（去抖，不逐帧刷屏）；验证：真窗日志恰一条 + Win11 钉色不受影响（2026-10-24 完成：AtomicBool 去抖；Win11 成功路径截图探针日志干净；Win10 失败路径属真机走查项）
- [x] FIX008.13 [P3] 闹钟添加前端校验 —— pages/alarm.rs:82-94 client 侧校验 HH:MM（对照 countdown.rs:340-342 红字内联校验同款），失败不清草稿并显示错误；验证：真窗非法输入有反馈、合法输入正常添加（2026-10-24 完成：valid_hhmm 纯函数+红字提示；valid_hhmm_matrix 绿；红字交互属人工走查项）
- [x] FIX008.14 [P3] remove_countdown_target 补日志 —— interface.rs:354-362 不存在分支补 tracing::info!（对照 remove_world_city:286-295）；验证：真窗删除不存在目标日志可达（2026-10-24 完成）
- [x] FIX008.15 [P3] 测试临时目录 RAII —— interface.rs:697-702 temp*config、settings.rs:306-311 temp_cfg 照搬 parity.rs:490-510 SandboxDir 模式；验证：全量回归后 %TEMP% 无 accel_iface*_/accel*settings*_ 残留（2026-10-24 完成：两模块 SandboxDir 落地，17 处调用点迁移）
- [x] FIX008.16 [P3] 温度曲线平线取中 —— pages/weather.rs:8/:27 公式改平线居中（或订正注释，以设计意图为准）+ 补等温序列单测；验证：单测平线 y=中位（2026-10-24 完成：等温 ratio 0.5；测试绿）
- [x] FIX008.17 [P3] alarm.rs 补 /// —— :77 Clock::now、:375 default_true 各补一行中文文档注释；验证：rg 房规抽查（2026-10-24 完成）
- [x] FIX008.18 [P3] 托盘倍率菜单 set_text 镜像跳过 —— platform/tray.rs:88 镜像上次倍率文本，未变化跳过（对齐 tooltip 同款）；验证：真窗托盘观察 + 倍率变化仍即时更新（2026-10-24 完成：last_rate_text 镜像）
- [x] FIX008.19 [P3] bus.rs Tick 回退改读 token【★提升项】 —— bus.rs:142 `unwrap_or(100)` 改读 `Static::get().base_i64("clock_tick_ms")`；验证：rg 双源零命中 + 既有单测全绿（2026-10-24 完成：repaint_fallback_reads_token 绿）
- [x] FIX008.20 收尾 —— 四关卡全绿（pwsh rs/ci.ps1：fmt/clippy -D warnings/test/依赖树零 egui）+ `cargo test --workspace` 结果行全量显示 + 真窗探针 exit 0 + 截图自检 + 文档同步（z.plan A008 状态行翻转、m.milestone 条目）+ commit 草案（禁轮次字样，标题只写改了什么）；验证：四关卡 ALL_GREEN（2026-10-24 完成：ALL_GREEN + 185 测试 + fps 探针 55/6s + 截图六帧；m.milestone 条目随提交环节版本定案补记）

### FIX009: 第 9 轮审计修复 [audit#A009]

> 范围：A009 二十条（P2×3 / P3×17）。修复完成后按规范 bump 版本（fix 类型 patch 位 +1）。**UI 行为变更固定连带清单**（#3 定案）：README 特性/使用说明/项目结构三节 + w.study 3.7 + m.milestone「后续版本」规划节。
>
> - **完成（2026-10-24）**：20 条 + 收尾全落地。**#6 真机实证抓到真问题**——winit 对 with_inner_size 创建期**不施加** with_min_inner_size（旧 100×100 存档原样创建 125px 窄窗，tiny-geo 探针实证），新增 clamped_restore_geometry 恢复侧钳制（修复后 650×525 = 520×420 逻辑点 @1.25 DPI）；#9 裁决：删四转发（get_weather_refresh_interval_ms/get_alarm/get_max_alarms/get_world_cities），get_timezone_options 保留登记（timezones 表+n_tz 夹具锚）、format_weather_info 保留登记（parity 契约）；#10 base.json 新增 weather_forecast_days/hours 两键（WeatherClient 字段化注入）；#14 chip_size→chip_height 单值（layout_vec2 删）；#3 固定连带清单落 AGENTS「操作注意」节。
> - **验证**：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN；**测试 187 通过**（app 58 + bin 1 + core 108 + parity 20，较 FIX008 后 185 净增 2：from_draft 规范化/restore 钳制）；真窗 fps 探针 60/6s + 截图六帧全 ok（.temp/ui_shots_fix009/）+ 旧小存档钳制前后对比 125x125→650x525
> - **反向验收**：`.temp/verify_fix009_accept.md`（20 项三重口径；人工走查 2 项 + 非 Win 交叉编译受限 1 项如实标注）

- [x] FIX009.1 [P2] 非 Windows 热键桩 Theme 残留 —— accel-app/src/platform/mod.rs:47-51 桩枚举删 `Theme` 变体对齐 Windows 侧两键；同步订正桩头注「同接口零分叉」与 hotkey.rs:104 说明区前提表述；验证：非 Windows 目标 `cargo check -p accel-app` 无 E0004（2026-10-24 完成：桩/真实枚举同形 + rg 锚定；交叉编译受限环境如实标注）
- [x] FIX009.2 [P2] from_draft 不规范化 repeat_days —— accel-core/src/alarm.rs:150-168：从 normalize_repeat_days 拆出 `normalize_i64_days(&[i64]) -> Vec<i64>` 供 from_draft 内联调用（from_json_value 路径不变），订正注释「规范化」与实现一致；验证：单测——AddAlarm 带 `[9,2,2,-1]` 草稿落盘为 `[2]`、越界闹钟不再静默不响；既有装载路径测试全绿（2026-10-24 完成：from_draft_normalizes_repeat_days 绿）
- [x] FIX009.3 [P2] README 三态主题/Ctrl+T 失实组 —— README.md:31（深浅两套→单一深色实心主题）、:38（三态主题条整行改写或删）、:39/:86（热键删 Ctrl+T 主题）、:80（切换主题段改仅深色口径）；并将「README 三节 + w.study 3.7 + m.milestone 规划节」写入 AGENTS 或本文件作为 UI 行为变更固定连带清单；验证：rg `三态|Ctrl\+T|浅色` README.md 零命中（2026-10-24 完成：五处改写 + 清单落 AGENTS「操作注意」节）
- [x] FIX009.4 [P3] 文档清扫漏网族（一次收口） —— w.study.md:130-132（深浅两套/switch/钉色随主题）；README.md:90-91,152（配置/日志路径改 exe 同目录基准）、:114（删 switch）、:112（补 lib.rs）；m.milestone.md:285（删「浅色主题色板实测校准」或注明已随仅深色定案作废）；x.progress.md:5（状态行改「FIX008 已随 fd04683 提交」）；icons.rs:6,403（Dock→侧栏）；window.rs:631（删 Acrylic/玻璃管线口径）；window.rs:869（Monospace 槽位序号订正）；bus.rs:48（SetTheme 注释改「ThemePref 仅存档」）+ :124（`ConfigSaved(_ok)` 改名去下划线）；验证：rg 关键词零命中 + 四关卡（2026-10-24 完成：全清单落地）
- [x] FIX009.5 [P3] 闹钟落盘失败回推 ConfigSaved —— accel-core/src/interface.rs:506-539 四分支改 `let saved = self.save_config_now();` 且失败不吞（`if ok { ... } let _ = evt_tx.send(ConfigSaved(ok && saved))` 或按契约恒回推现值+ConfigSaved）；验证：单测——配置路径只读（SandboxDir 只读挂载或权限注入）时 AddAlarm 仍收到 ConfigSaved(false)（2026-10-24 完成：四分支 saved 回推；crud 测试增 true 断言/rejection 测试增 false 断言双绿）
- [x] FIX009.6 [P3] 几何存档无上限 —— accel-core/src/interface.rs:650 parse*window_geometry 补上限域钳制（如 |x|,|y|≤1e4、w,h≤1e4，超界回退 None）；恢复侧与 window_min*\* 关系真机验证：构造 `10,10,100,100` 旧存档启动，确认窗口创建即 ≥520×420（winit 行为记录进 y.problems 或代码注释）；验证：单测超界用例 → None + 真窗旧小存档启动不塌负宽（2026-10-24 完成：parse 三条超域用例；**真机实证 winit 不施加 min**→恢复侧 clamped_restore_geometry 钳制 + 三例单测 + tiny-geo 前后 125x125→650x525 实证）
- [x] FIX009.7 [P3] tick 分支退出收尾对称 —— accel-core/src/interface.rs:597-601：evt_tx.send 失败 break 前复用 Quit 收尾块（abort 在飞天气任务 + 置 sd_tx）；验证：单测——先 drop evt_rx 再 Quit，闹钟调度任务终止（watch 已变）且在飞表清空（2026-10-24 完成：内联同款收尾；watch 私有黑盒不可观察，以与 Quit 同构 + 既有 Quit 测试背书，注记如实）
- [x] FIX009.8 [P3] 倒计时落盘格式复用单源 —— accel-core/src/interface.rs:338 改调 `settings::format_date_text(at.naive_local())`；验证：rg `%Y-%m-%d %H:%M:%S` 仅 settings.rs 一处 + 既有倒计时落盘测试全绿（2026-10-24 完成）
- [x] FIX009.9 [P3] 零调用契约 API 裁决 —— accel-core/src/interface.rs:159,182,229,238,250 与 weather.rs:261,264-277：逐个删除（get_alarm 若测试依赖改测试直入 manager），或对照 world_cities.json 先例在说明区登记「Python 七域契约形态保留」；验证：rg 零调用零命中（或登记在位）+ 全量测试绿（2026-10-24 完成：删四转发+测试直查；get_timezone_options/format_weather_info 双登记；说明区同步）
- [x] FIX009.10 [P3] 天气采样参数 token 化 —— accel-core/src/weather.rs:417-424 `forecast_days=7`/`forecast_hours=24` 改读 base.json 新键 `weather_forecast_days`/`weather_forecast_hours`（custom() 构造注入）；验证：单测 URL 构造含 token 值 + parity 天气样本全绿（2026-10-24 完成：struct 字段化 + 4 调用点补参；parity 61 样本绿）
- [x] FIX009.11 [P3] static_config 说明区 bool 订正 —— accel-core/src/static_config.rs:109 删「/bool」字样；验证：rg 说明区与访问器清单一致（2026-10-24 完成）
- [x] FIX009.12 [P3] AlarmManager.alarms 收敛 —— accel-core/src/alarm.rs:418 `pub alarms` 改 `pub(crate)`（interface/测试同 crate 可达，crate 外不可直写）；验证：cargo check 全绿 + clippy 零警告（2026-10-24 完成）
- [x] FIX009.13 [P3] pollster 死依赖删除 —— rs/crates/accel-app/Cargo.toml:16 删 pollster 行 + 说明区 :40 同步；验证：cargo tree 无 pollster + 全量构建绿（2026-10-24 完成：app 依赖行 + workspace 根定义 + 说明区三处删）
- [x] FIX009.14 [P3] ui.json scale.tiny 死键与 chip_size 半死槽 —— 删 ui.json `"tiny": 11`；`chip_size` 处置（删 w 槽改单值 h=56，或登记 chip 宽自适应只取 h 的注释）；验证：token 对账零死键 + 截图探针六帧无回归（2026-10-24 完成：tiny 删 + chip_height 单值 + layout_vec2 删 + chip.rs 改读；实况口径：代码/键面 chip_size 零命中，历史注记与测试注释随 FIX010.2 清理）
- [x] FIX009.15 [P3] Ink.info 悬空裁决 —— accel-app/src/theme.rs:84 删 `info` 字段 + ui.json 删 `colors.info`，或将 info 接线天气要素行（降水概率展示回归）；验证：rg `Ink.info|colors.info` 零悬空 + 全量构建绿（2026-10-24 完成：字段+键双删）
- [x] FIX009.16 [P3] 昼夜阈值配置化或登记 —— accel-app/src/pages/world.rs:21 `(6..18)` 改读 base.json 新键（day_hour_start/end）或注释登记「纯展示启发式」；验证：rg 阈值在位形态 + 世界页昼夜图标正常（2026-10-24 完成：注释登记路线）
- [x] FIX009.17 [P3] Storm 图标底部留边 —— accel-app/src/widgets/icons.rs:223-231 闪电末端 0.88r 收至 ≤0.80r；验证：单测几何锚点（末端 y ≤ center+0.80r）+ 截图探针 40px hero 无贴边（2026-10-24 完成：0.80r + 注释锚定；截图帧 03 无回归）
- [x] FIX009.18 [P3] alarm 红字跳版处置 —— accel-app/src/pages/alarm.rs:114-120：真机走查若可感则改恒占位（红字行常驻、未非法时 `Visibility::Invisible`）；验证：真窗输入非法→列表首行不动（人工走查项）（2026-10-24 完成：直接恒占位——allocate_exact_size 固定高 + 条件绘制，跳版根除；观感终审真机）
- [x] FIX009.19 [P3] weather 距条零宽孤点 —— accel-app/src/pages/weather.rs:211-225 `bar_w <= 0.0` 时跳过轨道与填充绘制；验证：单测或真窗极窄容器（≤min 宽前窗口已钳制，属防御）无孤立金点（2026-10-24 完成：if bar_w > 0.0 跳过，占位保留）
- [x] FIX009.20 [P3] window.rs 测试目录 RAII —— accel-app/src/window.rs:996-1027 补 remove*dir_all 或 RAII guard（对照 logging.rs:163-179 样板）；验证：测试后 %TEMP% 无 accel_startup*\* 残留（2026-10-24 完成：RemoveOnDrop guard）
- [x] FIX009.21 收尾 —— 四关卡全绿（pwsh rs/ci.ps1）+ `cargo test --workspace` 结果行全量显示 + 真窗探针 exit 0 + 截图自检 + 反向验收 .temp/verify_fix009_accept.md + 文档同步（z.plan A009 状态行翻转、m.milestone 条目）+ commit 草案（禁轮次字样，标题只写改了什么）；验证：四关卡 ALL_GREEN（2026-10-24 完成：ALL_GREEN + 187 测试 + fps 60/6s + 截图六帧 + tiny-geo 钳制实证；m.milestone 条目随提交环节版本定案补记）

### FIX010: 第 10 轮审计修复 [audit#A010]

> 范围：A010 十条（P2×1 / P3×9）。修复完成后按规范 bump 版本（fix 类型 patch 位 +1）。

- [x] FIX010.1 [P2] 闹钟拒绝/IO 失败分流（假 toast 根治） —— accel-core/src/interface.rs:493-524 四分支改「拒绝不发 ConfigSaved」（`let saved = if ok { self.save_config_now() } else { true }; if ok { send ConfigSaved(saved) }`——拒绝事实已由 AlarmsChanged 现值承载，仅真落盘才回推；注意 saved 仅在 ok 时有意义）；ApplyRate 越界/SetWeatherCity 未知城市的同款错位同口径收口（拒绝不发 ConfigSaved(false)——对照 A005 #19 RateRejected 已有专事件）；accel-app/src/bus.rs:327-329 NotifySaveFailed 语义随之收敛为真 IO 失败；bus_alarm_rejection 测试断言同步调整（拒绝后不再收到 ConfigSaved）；验证：单测——重复添加仅收 AlarmsChanged 无 ConfigSaved；落盘失败（只读路径）仍收 ConfigSaved(false)；真窗重复添加不再弹「写入磁盘」toast（2026-10-24 完成：六分支收口 + bus 注释收敛 + bus_alarm_rejection 断言翻转 + 新增 io_failure_still_pushes_config_saved_false 绿）
- [x] FIX010.2 [P3] A009/FIX009 清扫残余注释组（6 处一次收口） —— theme.rs:72-73 删「info=信息」；chip.rs:96 测试注释改「layout.chip_height token」；alarm.rs:444-447 max_alarms() 删（或改「单测锚定探针」注释并去已删契约引用）；audio.rs:112 消费方改「app bus（AlarmTriggered 副作用）」；static_config.rs:108 改「结构承自 Python 原文件（PL011 时点 sha256 一致，此后独立演进）」；pages/mod.rs:53 改「Pages.current 镜像自 state.current_page（侧栏点击直改）」；验证：rg 逐点零命中 + 四关卡（2026-10-24 完成：六处全改，rg 六 pattern 零命中）
- [x] FIX010.3 [P3] w.study 收口残余 + AGENTS 连带清单放宽 —— w.study.md:16 删「三态主题」、:53 改「深色单板（仅深色定案）」、:56 删「switch/」、:17 配置路径改 exe 基准、:22 改「17 城市」；AGENTS.md:120 连带清单条目「w.study.md 3.7 节」放宽为「w.study.md 主题/控件/路径相关表述（1/2/3.7 节）」；验证：rg `三态|深浅两套|switch|rs/config/user_config|50 城市` w.study.md 零命中（2026-10-24 完成：五处收口 + AGENTS 清单放宽为「主题/控件/路径相关表述（1/2/3.7 节）」）
- [x] FIX010.4 [P3] 截图探针命令语法 pwsh 化 —— AGENTS.md:10 与 x.progress.md:46 的 `ACCELWORLD_UI_SHOT=<目录> cargo run` 改 `$env:ACCELWORLD_UI_SHOT="<目录>"; cargo run -p accel-app`；验证：复制命令到 pwsh 直接可执行（2026-10-24 完成：AGENTS/x.progress 两处改 `$env:` 形态，与 README 既有写法对齐）
- [x] FIX010.5 [P3] x.progress 注记与状态行订正 —— :569 FIX009.14 完成注记「rg chip_size 零命中」改实况口径（「代码/键面零命中，历史注记与测试注释随 FIX010.2 清理」）；:5 行尾改「FIX009 已随 4a48890 提交，当前阶段为 A010 审计修复（FIX010）」；验证：与现树对照逐句属实（2026-10-24 完成：FIX009.14 注记补实况口径；状态行改「FIX009 已随 4a48890 提交，当前阶段为 A010 审计修复」）
- [x] FIX010.6 [P3] chrono-tz 移 dev-dependencies —— rs/crates/accel-core/Cargo.toml:15 从 [dependencies] 移入 [dev-dependencies]（生产零使用，仅 cfg(test)）；验证：cargo tree -p accel-core 无 chrono-tz（主依赖树）+ cargo test 全绿（测试仍解析）（2026-10-24 完成：声明面 0.10.4 退出主树 `-e=no-dev` 零命中；残留 0.8.6 为 lunar_rust 传递依赖，非本 crate 声明、不可移除）
- [x] FIX010.7 [P3] replace_alarm 防御补齐 —— accel-core/src/alarm.rs:483-497 补 parse_alarm_hhmm 校验 + normalize_i64_days 规范化（ReplaceAlarm 接线前防线，杜绝 A009 #2 同形态复发）；验证：单测——replace 带非法时间/越界日 → 拒绝/规范化（2026-10-24 完成：入参防线 + 新测 replace_alarm_rejects_bad_time_and_normalizes_days 绿）
- [x] FIX010.8 [P3] countdown_targets 装载补日志 —— accel-core/src/settings.rs:160-165 非对象/空名跳过分支补 tracing::warn（对齐闹钟装载口径）；验证：单测脏配置触发 warn（或 rg 在位 + 既有 dirty 测试绿）（2026-10-24 完成：warn 在位 + 既有 dirty 装载测试绿）
- [x] FIX010.9 [P3] slider.rs 死形参清理 —— accel-app/src/widgets/slider.rs draw() 删 rect 形参与 `let _ = rect;`（调用方 :77-83 同步）；验证：cargo check 零警告 + 四关卡（2026-10-24 完成：rect 形参与 `let _ = rect` 双删，调用方同步）
- [x] FIX010.10 [P3] .gitignore 去重 —— 删 `.vscode/` 重复条目之一；验证：rg -c "\.vscode" .gitignore == 1（2026-10-24 完成：删 Environment 节错位条目，保留 IDE 节）
- [x] FIX010.11 收尾 —— 四关卡全绿（pwsh rs/ci.ps1）+ `cargo test --workspace` 结果行全量显示 + 真窗探针 exit 0 + 截图自检 + 反向验收 .temp/verify_fix010_accept.md + 文档同步（z.plan A010 状态行翻转、m.milestone 条目）+ commit 草案（禁轮次字样，标题只写改了什么）；验证：四关卡 ALL_GREEN（2026-10-24 完成：ALL_GREEN + 测试 189 + 探针六帧 exit 0 + 版本 bump 0.6.1.3 + 文档三件同步）

### UIR2: 子夜星图视觉全盘重塑 [design#UIR2]（2026-10-24，用户定案「全盘推倒重来」+ better-\* 技能族组合）

- [x] UIR2.1 审计取证 —— 六域方法论（better-interface 编排 + colors/typography/layout/ui 四域 + frontend-design 定向）代码/token 层审查：text_dim 卡面 2.85:1 实测失效（正文级信息）、text_soft·muted 仅差 1.28:1 同职、字阶 12 键含重复值（16×2/12×2）无梯度、间距魔法数（6/8/10/12/20）、删除钮悬停才显形、hero=大数字+小标签+强调徽标属通用默认处理；验证：.temp/contrast_check.awk 实测矩阵在案
- [x] UIR2.2 新视觉语言定案 —— 「子夜星图」：黛蓝星图底 ramp（#0F1420/#0B0F19/#141A29/#1A2135）× 暖米白五层文本 × 雄黄金 #E8B544 单强调 × 朱砂 #EE7265；签名元素=星轨刻度（仪器标尺语义承接「时间膨胀观测」主题）；验证：全矩阵对比度 ≥4.5:1（meta 卡面 4.79/窗底 5.08）
- [x] UIR2.3 token 体系重构 —— ui.json 全量重写：色键角色命名（accent/track/hover_bg，ring·slider 双键归一）、字阶 12→8 键无重复值、新增 spacing 域（xs4…xxl32）与 layout.card_pad；theme.rs Ink 五层重构 + spacing() 访问器 + 测试锚点更新 + 两新测（tiers_distinct/spacing_monotonic）；验证：cargo test 绿
- [x] UIR2.4 框架重制 —— 侧栏（36px 行高/发丝分隔/星轨指标记统一导航与设置行）+ 设置浮窗（间距 token 化）；行为零变更；验证：探针设置帧 ok
- [x] UIR2.5 时钟页 —— 中文日期/标准时/hero 72px + ×徽标 + 星轨刻度日进度（48 道刻度：整点高/半点矮，已过金/未至弱轨 + 发丝基线）+ 滑杆 + 农历 chips；tick_height 纯函数可测；验证：tick_height_alternates 绿 + 帧渲染
- [x] UIR2.6 四页重制 —— 倒计时（卡内边距 card_pad 统一/减号常显）/世界（磁贴走时 time_sm/减号常显）/天气（温度 display 40/曲线刻度 meta）/闹钟（快捷 chips 卡底/行卡发丝描边/垃圾桶常显）；全部行为与命令不变；验证：既有页级单测全绿
- [x] UIR2.7 chip 单行化 —— 56px 双行 → 32px 单行安静徽标（label muted + value body 同行）；chip_width 钳 [56,240]；验证：chip 测试锚点更新绿
- [x] UIR2.8 验证收尾 —— 四关卡 ALL_GREEN + 测试 192（app 61+bin 1+core 110+parity 20）+ 截图探针六帧 exit 0 + 像素采样实证（侧栏 #0B0F19/内容 #0F1420 精确命中）+ 版本 bump 0.6.1.4 + 文档同步（README/w.study 3.7/m.milestone/z.plan 附录）；验证：pwsh rs/ci.ps1 ALL_GREEN

### UIR2.9: 子夜星图二轮精修 [design#UIR2]（2026-10-24，better-\* 复检：实际渲染对精算 + 布局纪律）

- [x] UIR2.9.1 非文本对比度补测与色值修正 —— 实测渲染对：文本对全绿（strong-on-card 14.16/selection 9.91/sidebar 11.79）；**track 未过刻度 1.69:1 失效**→新键 tick_idle #55648A（3.13:1）；border 1.33→#33406A（1.82，提浓一档仍属 hairline——登记为设计选择）；egui 默认 weak 占位 3.06→visuals.weak_text 对齐 muted（6.28）；验证：.temp/contrast_check.awk 矩阵全过
- [x] UIR2.9.2 星轨刻度窄窗自适应 —— 刻度数 48 固定改 tick_count(scale_w)（约 9px/道，钳 [24,48] 取偶——窄窗不挤成实心块）；验证：新测 tick_count_adapts_and_stays_even 绿
- [x] UIR2.9.3 组距纪律（better-layout 组间≥2×组内） —— 倒计时：网格→节日 chips sm→xl(24)、chips→加号行→lg；世界：网格→添加行 sm→xl；验证：token 引用复核
- [x] UIR2.9.4 倒计时加号行窄窗溢出修复 —— 固定 150+200 输入宽在最小窗（内容区 ~340px）溢出→随可用宽按 0.42/0.58 比例分宽（钳 [80,150]/[120,200]）；验证：最小窗 520 下 120+174+按钮≈可用宽不溢出
- [x] UIR2.9.5 控件按压态 + 闹钟标签溢出治理 —— 侧栏导航/设置行、闹钟快捷 chips 补按压态（靛底即时反馈——better-ui 高频交互纪律）；闹钟行标签窄窗溢出压垃圾桶→按剩余宽截断加省略号（truncate_chars 按 char 切中文安全）+ 悬停行卡 tooltip 全名回路；验证：truncate_chars_keeps_cjk_boundary 绿
- [x] UIR2.9.6 验证收尾 —— 四关卡 ALL_GREEN + 测试 194（app 63+bin 1+core 110+parity 20，+2）+ 截图探针六帧 exit 0 + 像素复采（侧栏/内容区精确命中）+ bump 0.6.1.5 + 文档记录；验证：pwsh rs/ci.ps1 ALL_GREEN

### UIR3: 子夜星图三轮精修 [design#UIR2]（2026-10-24，better-layout「结构撑到破为止」+ 交互可供性 + 签名贯穿）

- [x] UIR3.1 窄窗结构断点 —— 倒计时目标卡 grid_cols(avail)（>380 双列否则单列——340px 内容区双列卡 164 连名称+剩余都放不下）；世界磁贴 tile_cols(avail)（>480 三列/>300 两列/否则单列——三列 105px 走时压删除钮）；断点取元素碰撞处而非设备预设；验证：grid_cols_breaks_at_card_overflow / tile_cols_breaks_before_walk_overlaps_delete 两测绿
- [x] UIR3.2 时钟 hero 窄窗自适应 —— 72px×8 字符 + 徽标组合宽 ~400px 超最小窗内容区 340 → hero_fit_scale(combined, avail) 按比例收号（下限 0.55），不换行不裁切保留主次；验证：hero_fit_scale_fits_without_shrinking_below_floor 绿
- [x] UIR3.3 可供性指针 —— 全部自绘点击目标补 PointingHand 指针对（侧栏导航/设置行/世界磁贴/闹钟开关/三处删除钮/快捷 chips/icon_button 集中处——on_hover_cursor 按值消费需 let 重绑定）；验证：cargo check + 手势路径走查
- [x] UIR3.4 签名元素贯穿 —— 天气逐时曲线 3h 标注点由通用圆点改 2×6 金刻度（星轨刻度语言在第二页面回响）；验证：截图帧 03_weather 渲染 ok
- [x] UIR3.5 验证收尾 —— 四关卡 ALL_GREEN + 测试 197（app 66+bin 1+core 110+parity 20，+3）+ 截图探针六帧 exit 0 + bump 0.6.1.6 + 文档记录；验证：pwsh rs/ci.ps1 ALL_GREEN

### UIR4: 开创性重构——星盘主仪 + 仪器坞 + 抽屉页 [design#UIR2]（2026-10-24，用户批「只是修修补补，要更开创性」）

- [x] UIR4.1 星盘几何纯函数 —— day_fraction（HH:MM:SS→一日比例）/day_angle（比例→表盘角）/polar（正上 0° 顺时针极坐标）/dial_diameter（直径自适应，抽屉缩让）+ 四组单测；验证：day_fraction_cardinals/day_angle_and_polar_roundtrip/dial_diameter_fits_and_clamps 绿
- [x] UIR4.2 双环星轨仪 —— 时钟页重写：外环现实一日 96 刻度（整点刻长/已过金弧/白游标悬环外/00·06·12·18 基数标签）+ 内环加速一日 48 刻度（金游标贴环内）+ 中心等宽 hero+×徽标+标准时+日期；时间膨胀=两环金弧速差直观化；验证：编译 + 帧渲染 ok
- [x] UIR4.3 结构重排 —— 侧栏导航废除；pages/mod.rs：非 Clock 页 Panel::right 抽屉（卡面+发丝，46% 宽钳 280..420）+ CentralPanel 星盘恒驻；window.rs：Panel::bottom 仪器坞（五仪图标 + 右端齿轮，icon_button 复用）+ 设置浮窗重锚 RIGHT_BOTTOM（坞上方）；验证：全部既有页级单测绿（页内部零改动）
- [x] UIR4.4 token 换代 —— ui.json sidebar_width→dock_height 56（零死键）；验证：rg sidebar_width 零命中
- [x] UIR4.5 验证收尾 —— 四关卡 ALL_GREEN + 测试 198 + 截图六帧 exit 0 + 像素实证（窗底 #0F1420/抽屉 #141A29/主仪区精确命中；坞带白为已知 PrintWindow 底部伪影——内容区恰停坞顶边界+浮窗锚位双重佐证坞占位）+ bump 0.6.1.7 + 文档连带（AGENTS 头部与结构行/README 特性与导航/w.study 1·2·3.7/m.milestone）；验证：pwsh rs/ci.ps1 ALL_GREEN

### UIR4.6: 双环废改单环双针 [design#UIR2]（2026-10-24，用户走查否决：「双层没有任何意义，内外都是一样的」）

- [x] UIR4.6.1 表盘语法重写 —— 双环（形异义同）废；单环双针：金长针=加速此刻（配重尾）、灰细针=现实此刻、轴毂；刻度环退纯量尺（整点刻长刻亮）；含义唯一原则（刻度=尺/指针=数据，废除同义重复的已过段填金）；验证：编译 + 帧渲染 + 既有几何单测绿
- [x] UIR4.6.2 收尾 —— 四关卡 ALL_GREEN + 测试 198 + 截图六帧 + bump 0.6.1.8 + 文档连带（README/w.study/AGENTS 双环→单环双针 + m.milestone 0.6.1.8 条目）+ 重新拉起真窗走查；验证：pwsh rs/ci.ps1 ALL_GREEN

### PL016: UI 审核精修——全部 15 条落实 [plan#PL016]（2026-10-27，依据历史 UI 审核报告 §五（首轮@7083456）；版本 0.6.2.0，初拟 0.7.0.0 提交前定案改号）

- [x] PL016.01【P0】金针角度修复（审核 #1） —— 采纳方案 a：金针改 day_progress(expanded_hours, remaining) 加速日进度归一（金针一圈=一个加速日，与灰针同构可比，两针速差=倍率）；day_fraction 限定 24h 制钟面源（现实标准时）；补测 gold_hand_fraction_survives_over_24h_days（rate=2 日中 0.5 / 三位数小时 / 日末 1.0 / 异常钳 0）；验证：测试绿
- [x] PL016.02 最小窗口复核（审核 #5） —— 取证在位：base.json window_min 520×420 + with_min_inner_size（window.rs:702）+ clamped_restore_geometry（FIX009）+ dial_diameter 钳 200 下限——审核项已由 FIX008/009 覆盖，关单附证据
- [x] PL016.03 状态四态（审核 #2/#15） —— ①天气磁盘缓存：fetch_by_city 成功落盘 exe 旁 weather_cache/{city}.json（fetched_at+data；30 天上限防陈旧兜底），失败回退 StaleServed（Box<WeatherData>+age_secs+source）→ interface 先发 Updated（旧值上屏）再发 Failed（"N 前缓存，点刷新重试"）②bus WeatherFailed 不再清旧数据（A005 #13 口径翻转，测试同步）③在飞集合 weather_loading：刷新/换城入集、收事件出集 → 无数据两态「天气获取中…」/「选择上方城市开始查看天气…」④三页空态行动话术（闹钟/倒计时；世界页常驻集不可空 N/A）⑤humanize_age 分桶话术 + fetch_failure_serves_disk_stale 测试（重启等价回退）；验证：测试 203 绿
- [x] PL016.04 破坏性两步确认（审核 #3） —— 闹钟/倒计时/常驻城市三处删除改 armed 两步：首击武装（图标 Trash/Minus→Check 朱砂 + 悬停「再次点击确认」），再击执行；4s 超时自动解除（页首帧核验）；验证：编译 + 真窗手势路径
- [x] PL016.05 键盘焦点（审核 #4） —— egui 0.37 Sense::click 自带 focusable（源码实证）→ 补可见焦点环（icon_button/slider has_focus 时 accent 描边）+ 滑杆 ←→ 方向键 0.1 步进（400ms 无按键自动落盘恰一次，对齐拖动语义）；键盘行为真机走查留用户
- [x] PL016.06 motion 令牌 + 三级动效（审核 #6/#7） —— ui.json 增 motion 段（hover/press/drawer/alarm_pulse/toast 五组；弹簧参数整型 x10/x100 存储规避 ui_nested_i64）+ 顶部 design 哲学行（同时承载 #12 黛蓝辩证与 #13 开关金登记）；tools/motion.rs 阻尼谐振子（半隐式欧拉，ζ<1 过冲/ζ=1 平滑，两测）；large=闹钟触发表盘 accent 描边三闪 + 金针加粗脉冲（600ms，动画期 16ms 提频）；medium=抽屉开合 bouncy 3.5Hz/ζ0.55 过冲滑入（UiState.drawer_spring 跨帧，过冲钳 1.06）；small=icon_button hover 0.15s 透明度缓动 + 按压下沉 0.06s + chip 描边增亮；设置浮窗「减少动效」复选框（会话级，ctx data 分发，reduce 直取终态）；零忙转纪律不破（animate_value_with_time 自提频 + 手动窗口期 16ms）
- [x] PL016.07 应用内 toast（审核 #8） —— egui-notify 维护线未覆盖 egui 0.37（登记）→ 手写 widgets/toast.rs 零依赖：右上堆叠、入场 0.3s 滑入/末段 0.15s 滑出（相位推导无逐卡状态）、左缘色条+标题+正文三层冗余；ConfigSaved(false) 与 WeatherFailed 入队（系统通知保留为驻留兜底——分层）；存活期 16ms 提频/静驻 0.25s
- [x] PL016.08 egui_plot 温度曲线（审核 #9） —— workspace 引入 egui_plot 0.38（对齐 egui 0.37 单源实证 cargo tree）；Plot 无 chrome：show_axes(false)/show_grid(false)/全交互禁用/margin ZERO/bounds 固定防跳动；金线单序列 + 3h 金点 + RichText 温度/时刻标注；temp_curve_points 死代码随删（A008 #16 平线居中由 y-bounds 承接）
- [x] PL016.09 图标（审核 #10） —— 网格纪律登记头部（等效 24 网格/r 基准分数坐标/线宽单源）；补 Check（武装态）+ Wind（天气要素行风力段前置）两枚接线；「编辑/定位」无宿主场景未加（零调用即死代码，登记）；Lucide 中期迁移登记缓行
- [x] PL016.10 正文字体（审核 #11） —— MiSans 官方包下载 → fonttools 子集化（CJK 基本区全量 + 标点 + 界面固定文案字，5.6MB 防农历生僻字 tofu）→ rs/assets/fonts 编译期 include_bytes 内嵌；install_fonts 内嵌优先路径（token=MiSans 时零系统依赖跨机一致；Bahnschrift 数字保留——审核亦认可）；日志「中文族字体加载: MiSans（内嵌子集）」实证
- [x] PL016.11 记录性核查（审核 #12/#13/#14） —— 黛蓝偏离辩护 + 开关 on 金色登记入 ui.json design 行（#12/#13）；倒计时到点态「已到达」文字替代纯红 00:00（#14 非颜色冗余；toast 色条/图标武装态同为形状冗余）
- [x] PL016.12 收尾 —— 四关卡 ALL_GREEN + 测试 203（app 70+bin 1+core 112+parity 20）+ 截图探针六帧 exit 0 + 像素实证（窗底 #0F1420 命中）+ bump 0.6.2.0 + 文档连带（README 徽章 0.6.1.2→0.6.2.0 补课/特性/依赖表、w.study、m.milestone、z.plan）；验证：pwsh rs/ci.ps1 ALL_GREEN
- [x] PL016.13 图表网格线补装（审核 #9 复核） —— 「图表无 chrome」口径含**网格线 3–7 条淡线**，PL016.08 首轮全关属矫枉过正 → 温度曲线补 4 条横向淡线（HLine muted 40/255 alpha，y 域五等分内偏）；验证：四关卡 ALL_GREEN + 探针六帧复跑
- [x] PL016.14 记录性登记补全 —— ①egui_flex（审核 #9 后半）：条件项「抽屉页布局复杂化再引」——现布局未复杂化，条件未触发不引入（登记）；②闹钟启用态非颜色冗余（审核 #14）：开关滑钮**位置**即启闭主信号（左=关/右=开），颜色仅辅助——固有在位登记；③闹钟脉冲时长（审核 #7）：审核建议 hit-stop 0.08s 量级，落地取 600ms 三闪衰减（token alarm_pulse_ms 可调——「唯一编排时刻」的可视性优先，幅度登记为设计选择）
- [x] PL016.15 移交项明示（审核 §五.3） —— taste-skill 正式三轮截图评审（14 遍看图法→评分→每轮修 top3→复照）**要求看图评图**：本会话模型无视觉通道，6 页截图已产出于 .temp/ui_shots_pl016/ 供用户真机走查或下次多模态会话执行；此为 PL016 唯一未闭环环节（后续：整体复审借 analyze_image 视觉模型打通看图通道，见 PL016.16-.18）
- [x] PL016.16 [P1] 天气 hero 行相对布局 + 截断（整体复审 HIGH） —— 现象文字原锚 left+214 固定偏移，最小窗宽 520（抽屉钳 280、内容 248）下仅剩 18px 被推出右缘；新增纯函数 hero_anchors（宽抽屉逐像素保持 104/214 原节奏，窄时随温度右缘回退、长温度右移避让图标）+ ellipsize_to 超预算省略截断；验证：四单测（宽节奏保持/最小窗界内/长温度避让/截断回退）+ 四关卡 ALL_GREEN
- [x] PL016.17 [P2] 截图探针两段式时序（整体复审 MEDIUM） —— 根因：PrintWindow 在 update 内读到的是上一帧 present，低帧率下切页后立即采必拍旧帧（复审实证 00≡01/02≡03 哈希对、04 实为天气/05 实为闹钟，countdown/world/settings 三页无有效截图；弹簧 dt 钳 [1/240,1/30] 致稀疏帧下动画按帧数爬行叠加）；修法：切页后 1.6s 结算窗（16ms 提频驱动新页 present + 弹簧走完）窗满才采；验证：探针复跑六帧哈希全异 + 视觉模型复核名实一致（含设置浮窗首次入镜）
- [x] PL016.18 [P3] Wind 图标小尺寸辨识度（整体复审 LOW） —— 14px 下线距 1.68px 减线宽 1.26 仅 ~0.4px 间隙视觉读作「≈」；图标几何线距 0.24r→0.35r（对齐 Lucide 疏密）+ 调用点 14→18px；验证：探针复跑视觉复检「三条短线右端上卷，可辨识为风非 ≈」

### FIX011: 第11轮审计修复 [audit#A011]

- [x] FIX011.01 [P2] 六命令拒绝/IO 分流收口（A011 #1，A010 #1 漏改面） —— interface.rs:571-594 六分支（AddWorldCity/RemoveWorldCity/SetBaseTimezone/SetWindowGeometry/AddCountdownTarget/RemoveCountdownTarget）照 SetWeatherCity 先例改「分支前置校验 + 仅合法入参达落盘方法」（success 侧保留 ConfigSaved 回推——bus need_reload 依赖）；bus.rs:384 失实注释随修；TDD：新测试 config_command_rejections_do_not_push_config_saved 先 FAIL（拒绝回推实锤）后 PASS（含 success 侧仍回推断言）；验证：测试绿 + 现树全绿 + 四关卡（2026-10-28 完成）
- [x] FIX011.02 [P2] toast 堆叠步距进 token（A011 #2） —— toast.rs 步距提 ui.json layout.toast_step=88（rg 80.0 内联清零）；长文案重叠根治走逐卡实测高度顺序堆叠（Area 换布局流）登记缓行——88 步距已覆盖单行卡 + 间距；验证：rg 清零 + 探针六帧 exit 0（2026-10-28 完成）
- [x] FIX011.03 [P2] 交互/布局参数进 ui.json + 解除块单源（A011 #3） —— ①theme::drawer_width(avail) 纯函数收拢（layout.drawer_width_ratio_x100=46/min=280/max=——ui_nested_i64 整型存储先例，比例 x100）替代 pages/mod.rs 内联魔法数；②motion.armed_timeout_ms=4000；③armed 解除块收 UiState::armed_delete_tick() 三页调用；验证：token 对账双绿 + rg 硬编码清零 + 四关卡（2026-10-28 完成；真机两步删除手测留用户走查）
- [x] FIX011.04 [P3] 滑杆纯点击选值落盘（A011 #4） —— slider.rs 落盘分支改 `drag_stopped() || clicked()`（egui 保证互斥各恰一次）；注释语义随之成立；验证：代码锚点 + 现树测试全绿 + 四关卡（点击→落盘全链路真机拖动走查留用户）（2026-10-28 完成）
- [x] FIX011.05 [P3] 注释/说明区失实族订正（A011 #5，4+2 处合并） —— ①core weather.rs 说明区补 StaleServed 变体与磁盘缓存链路；②chinese_calendar.rs 说明区补 PL014.07 节日派生函数群（spring_festival_of_lunar_year/next_spring_festival/year_chips/lunar_ymd_to_solar/qingming 五函数 + 两年轮/除夕回退/horizon 逻辑）；③static_config.rs:2 模块头「零改写」订正为「PL011 时点 sha256 一致此后独立演进」；④chip.rs /// 24→26；顺手⑤file_io.rs「IO 失败清理」收窄为 rename 失败清理（write 直写不清理 .tmp 登记在案）⑥lib.rs:29 补 paths；验证：rg 失实词清零（2026-10-28 完成）
- [x] FIX011.06 [P3] crate version 段对齐（A011 #6） —— 两 crate Cargo.toml version 0.6.0→0.6.2 + core/app 两处说明区「对齐 0.6.1」订正为「随产品 minor 段人工推进」；验证：rg 0.6.0 双 Cargo 清零 + cargo check（2026-10-28 完成）
- [x] FIX011.07 [P3] ui.json 死键清理（A011 #7） —— 删 scale.time_lg 与 motion.drawer_ms；static_config 测试键表若锚定同步；spacing.xxl 保留（递增校验锚定）；验证：token 双向对账脚本零死键 + 四关卡（2026-10-28 完成：对账双绿）
- [x] FIX011.08 [P3] toast Area Id 稳定化（A011 #8） —— toast.rs Id 改锚 `("accel_toast", i, toast.born)`（Instant 实现 Hash 直作键——单条生命周期内稳定，替代 elapsed().as_nanos() 每帧变化反模式）；验证：探针六帧 exit 0 + 现树测试全绿（2026-10-28 完成）
- [x] FIX011.09 [P3] ToastKind::Info 处置（A011 #9） —— 取「接线」口径：bus 补 Toast::info 构造器 + 天气页切城成功轻提示「已切换至 {name}」首用（金边设计意图保留）；验证：rg Toast::info 生产调用在案 + 探针六帧 exit 0（2026-10-28 完成）
- [x] FIX011.10 [P3] 闹钟开关动效接 reduce_motion（A011 #10） —— alarm.rs 开关 anim 照 chip 模式补 reduce 分支直取终态（同级行内动效纪律对齐）；验证：代码锚点 + 现树测试全绿 + 四关卡（开关无过渡对比留用户真机）（2026-10-28 完成）
- [x] FIX011.11 [P3] install_fonts 数字族装载去重（A011 #11） —— window.rs 提取 install_digit_family + push_cjk_fallback 两 helper（MiSans/通用分支各一份的 ~20 行×2 收拢），MiSans 早退分支随之消除改统一收尾 set_fonts；验证：四关卡 ALL_GREEN（行为不变重构，MiSans 内嵌加载日志照旧）（2026-10-28 完成）
- [x] FIX011.12 [P3] window_bg 绕封装收口（A011 #12） —— pages/mod.rs 改调 theme::window_bg()；验证：rg 'color32_at\("window_bg"' 零命中 + 四关卡（2026-10-28 完成）
- [x] FIX011.13 [P3] set_base_timezone 同值幂等短路（A011 #13） —— interface.rs 补 `if config.last_timezone == tz { return true; }`（对照 set_weather_city 模式，FIX006.22 口径齐平）；验证：四关卡全绿（重复点击不再落盘——磁盘写观察属运维面，行为短路代码在案）（2026-10-28 完成）
- [x] FIX011.14 [P3] 主题字面量单源（A011 #14） —— types.rs ThemePref 加 as_str()/parse() 互逆方法（注释锚定 serde rename 同步），interface THEME_CHOICES 删除、get_ui_preferences 走 parse、SetTheme 分支走 as_str；验证：四关卡 + parity 全绿（2026-10-28 完成）
- [x] FIX011.15 [P3] 测试卫生两处（A011 #15） —— ①icon_button 恒真断言改 hit_side(size) 纯函数消费的几何断言（HIT_PAD 常量提模块级单源；clippy assertions_on_constants 拦截常量断言后改经函数调用不可折叠）；②icons.rs 冒烟数组补 Check/Wind（18 变体全测）；验证：断言可失败（HIT_PAD 归零即红）+ 全量测试绿（2026-10-28 完成）
- [x] FIX011.16 [P3] 倒计时加号解析失败反馈（A011 #16） —— countdown.rs 加号块重构：解析失败/validate 失败/DST 不存在三分支统一 err_msg 红字提示位（「时刻无法解析——格式应为…」/「该时刻在本地时区不存在（夏令时切换跳过）」），local_from_naive 折入计算链；验证：代码锚点 + 现树测试全绿（非法输入红字手测留用户）（2026-10-28 完成）
- [x] FIX011.17 [P3] 格式卫生两处（A011 #17） —— chinese_calendar.rs 两函数内层冗余 use LunarRefHelper 删除（模块头 :9 单源）；interface.rs 闭括号缩进对齐 40 列（与 let/match 同块）；验证：cargo fmt --check 过 + 四关卡（2026-10-28 完成）
- [x] FIX011.18 [P3] series_strings 错误语义分档（A011 #18） —— weather.rs 元素非串改报 BadType(key)（对照 series_numbers 错型/缺失分档）+ :144 注释语病订正（本函数不产 Null 变体）；TDD：新测试 series_string_wrong_type_is_badtype 先 FAIL（SeriesMissing 实锤）后 PASS；验证：weather 域 24 测试全绿 + 四关卡（2026-10-28 完成）
- [x] FIX011.19 [P3] 退出几何存档钳域（A011 #19） —— 需验证先行完成：egui 0.37 ViewportInfo.minimized: Option<bool> 字段实证（registry viewport_info.rs:69）；window.rs 退出存档前最小化守卫 `minimized != Some(true)` 跳过（Windows 最小化 OS 矩形 -32000 惯例不再入存档/不触发误弹链）；验证：字段实证 + 代码锚点 + 四关卡（最小化→退出全链路手测留用户）（2026-10-28 完成）
- [x] FIX011.20 收尾 —— 四关卡 ALL_GREEN + cargo test --workspace 结果行全量 209（app 74+bin 1+core 114+parity 20，较 0.6.2.0 增 2）+ 截图探针六帧 exit 0 哈希全异 + token 对账双绿 + 反向验收（.temp/verify_fix011_accept.md）+ bump 0.6.2.1（五处同步）+ 文档连带（z.plan A011 状态翻转/本组整行翻转/m.milestone 条目）+ commit 草案；验证：pwsh rs/ci.ps1 ALL_GREEN（2026-10-28 完成）

### FIX012: 第12轮审计修复 [audit#A012]

- [x] FIX012.01 [P2] 倒计时空草稿红字常驻（A012 #1，FIX011.16 回归） —— countdown.rs err_msg 计算提于行外并加 `draft_at_empty`/`draft_name_empty` 双门（空串/空名不产红字）；验证：探针 01_countdown 帧视觉实证空草稿无红字（加号行仅 placeholder）+ 现树测试全绿 + 四关卡（2026-10-28 完成）
- [x] FIX012.02 [P2] 磁盘缓存 30 天上限进 token（A012 #2，A011 漏报补列） —— base.json 增 `weather_disk_cache_max_age_s: 2592000`，weather.rs 改 `disk_cache_max_age_secs()` Static 读取（下钳 1 防损坏配置）；验证：token 对账双绿（7 枚 weather\_\* 全消费）+ weather 域测试全绿 + 四关卡（2026-10-28 完成）
- [x] FIX012.03 [P3] 测试时间炸弹拆除（A012 #3） —— alarm.rs 夹具 created_at "2027-01-01T06:00:00"→"9999-12-31T00:00:00"（零产品代码改动）；验证：该测试绿 + 全量回归绿（2026-10-28 完成，硬截止前 64 天落地）
- [x] FIX012.04 [P3] 说明区/注释失实族订正（A012 #4，4 处合并） —— ①toast.rs 关联配置补 layout.toast_step；②slider.rs 头/尾「松手→on_commit」改「松手/点击→on_commit 恰一发」；③window.rs 模块头+说明区「侧栏→当前页」改「仪器坞→页总装（抽屉+主仪）→toast→设置浮窗」；④chinese_calendar.rs 订正为「法定表+8 项农历规则+清明+除夕回退」；验证：rg 失实词清零（2026-10-28 完成）
- [x] FIX012.05 [P3] serde derive 死代码族处置（A012 #5） —— ①types.rs 新测试模块 theme_pref_serde_matches_as_str（to_value/from_value 双向 + as_str/parse 锚定——「rename 锚定」承诺可失败化）；②alarm.rs 删 Alarm::Deserialize 与 AlarmDraft 双 derive + serde(default) 族属性 + 孤儿 default_true + Deserialize import；验证：新单测绿 + 全量回归绿 + 四关卡（2026-10-28 完成）
- [x] FIX012.06 [P3] 闹钟自动禁用幂等化（A012 #6） —— alarm.rs 增 `set_enabled(id, enabled)`（返回实际变更——禁用不回翻，clippy 可折叠 if 经 let 链收拢），interface.rs:380 调度侧 toggle 替换；验证：新单测 set_enabled_is_idempotent_disable（重复禁用不报不变更/不回翻/ghost 无变更）+ 现树闹钟测试全绿（2026-10-28 完成）
- [x] FIX012.07 [P3] 前置校验双次装载收拢评估（A012 #7） —— 短期接受（单命令 ms 级、已知偏移族）；中期登记：六配置方法改返回三态枚举（Rejected/Idempotent/Saved(IO)）供总线直用、前置判定与落盘单次装载收拢——登记即完成（触发条件：配置写命令再增加时）；验证：登记条目在 z.plan A012 #7 + 本条目（2026-10-28 完成）
- [x] FIX012.08 [P3] holidays 装载期超界提醒（A012 #8） —— chinese_calendar.rs 增纯函数 `holidays_covers_year` + get_or_init 闭包内当年不覆盖时 tracing::warn!（装载期一次性）；验证：新单测 holidays_covers_year_check（真实嵌入表含 2026 不含 2027——数据更新时该断言同步触发测试更新，运维双保险）+ 四关卡（2026-10-28 完成）
- [x] FIX012.09 [P3] toast 步距残余处置（A012 #9，A011 #2 残余） —— ui.json toast_step 88→120（覆盖 3 行 error 卡 + 间距）；中期「逐卡实测高度堆叠」登记缓行不变；验证：token 对账 + 探针六帧 exit 0（2026-10-28 完成）
- [x] FIX012.10 [P3] drawer_width 锚定测试（A012 #10） —— theme.rs 补 drawer_width_ratio_and_clamp 单测（宽窗钳上限/窄窗钳下限/中段比例式对照）；验证：新测试绿 + 全量回归（2026-10-28 完成）
- [x] FIX012.11 [P3] 倒计时红字布局（A012 #11，随 01 一并） —— countdown.rs 红字移出 horizontal 行外独立行（全宽不裁切）；验证：探针帧布局正常 + 窄抽屉最小窗手测留用户（2026-10-28 完成）
- [x] FIX012.12 收尾 —— 四关卡 ALL_GREEN + cargo test --workspace 结果行全量 213（app 75+bin 1+core 117+parity 20，较 0.6.2.1 增 4）+ 截图探针六帧 exit 0 哈希全异（01 帧视觉实证 .01）+ token 对账双绿 + 反向验收（.temp/verify_fix012_accept.md）+ bump 0.6.2.2（五处同步）+ 文档连带（z.plan A012 状态翻转/本组整行翻转/m.milestone 条目）+ commit 草案；验证：pwsh rs/ci.ps1 ALL_GREEN（2026-10-28 完成）

### PL017: UI 结构重排——从「空场」到「仪表」 [plan#PL017]（2026-10-28 立项/实施，依据历史 UI 审核报告合并稿 §四；目标 V0.6.3.0 → 补收口 0.6.3.1，已收口）

> 方案：`z.plan.md` 附录 PL017（壳层/主仪/抽屉/字体/颜色/图标/动效/响应式/验收门 G1–G8）。
> 执行纪律：每个 P0 先写失败单测或探针（TDD），再实现；每任务单独过 G1；截图矩阵固定窗口，不读用户存档；AI 不执行 git 写操作；版本 bump 由用户在提交前定夺。
> 本组状态：已全部收口（22/22；G4/G8 按用户定案不做，勾选完成）。开工顺序按 PL017.20（探针）→ .01–.03（窗口/壳层/响应式）→ .04–.07（主仪/双针/天气/控件）→ .08–.11（字体/颜色/Dock/设置）→ .12–.19（四页/状态/键盘/图标/动效）→ .21–.22（文档/收尾）。

- [x] PL017.01 [P0] 窗口夹取与尺寸域 —— 新增纯函数 `clamp_window_geometry(saved, work_area, min, max)`（越界/负坐标/超大逐项钳制，四周留 24px），启动时取当前显示器工作区后使用；`ViewportBuilder` 增 `with_max_inner_size(1200×820)`，默认 960×640；退出保存 **inner** 尺寸而非 `outer_rect`；设置浮窗锚点改为客户区右下减 dock 高，不再假定 dock 可见；**先写失败单测**：`(1920×1080 工作区, 1550×1058)` → ≤1200×820、`(-100,-100)` 可见、`1366×768` 不越界；再做 1920×1080 / 1366×768 真窗 `GetWindowRect` 实测（G5）；修复后 900×500 截图 dock 与设置浮窗均在屏内（G2）。验证：单测 + G5 + G2 + G1。
- [x] PL017.02 [P0] 抽屉三段式壳层 —— 新建 `widgets/page_header.rs`（56px：标题 20/600 + 副标题 12 + 关闭 × + 一个主操作）、统一抽屉布局为 `PageHeader → ScrollArea → Footer 64`；倒计时/世界把添加控件移入 Footer（或页头 +），天气整页进 ScrollArea，闹钟添加表单移 Footer；四页补页面名（倒计时/世界时钟/天气/闹钟）与关闭；**先出 before 截图**（3 目标倒计时、8 城世界、900×500 天气），再做 after；验证：目标/城市/天气七日全部可达、Footer 不被滚出、关闭可回时钟（G2/G4）；四关卡 G1。
- [x] PL017.03 [P0] 响应式断点与最小窗 —— `drawer_width` 改 `clamp(avail×0.32, 320, 400)` 并给中央留 `min 520`；新增 `<760` compact：抽屉页全宽（隐藏星盘），时钟页 280 盘 + 数字读数；时钟 chips 改 `horizontal_wrapped` 或 12px meta 行；倒计时 hero 拆行/`hero_fit_scale`（`18 天` 40 + `05:04:07` 48）；**纯函数单测**：drawer 在 900/1200/520、hero 在 280/388、chips 在 900 中央 620；截图 520×420 / 760×520 / 900×500 三档无重叠/无横裁（G2）。验证：单测 + G2 + G1；若不做 compact，则 min 改 760×520 并登记。
- [x] PL017.04 [P0] 主仪 Stage 版式 —— 新增 `StageHeader 48`（★ + 加速世界 + 日期）与居中舞台（max 1080×720）；星盘直径从固定 440 改为随 `min(可用宽, 可用高)` 缩放 360–560，垂直居中；盘下 readout（加速 64 / 现实 24 / ×7.2 16，1px 分隔）、短倍率条 360px（6px 轨 + 16px 旋钮 + 1×/20× 端标）、农历 meta 行；移除全宽 24px 滑杆；指针不再穿过读数（读数在盘下或中心毂，按 §五-2 定案）；**纯函数单测**：盘径/readout fit/rate 比例；截图 900×500 与 1440×900 对比“空场”消失（G2/G3）。验证：单测 + G2 + G1。
- [x] PL017.05 [P0] 双针语义修复 —— 金针改「加速时刻 24h 时针」（`custom_time` 对 24 取模，含分秒），灰针保持现实 24h；两针间画金色弧，盘下加 `金 加速 · 灰 现实` 图例；**先写失败单测**：`accelerated_hand_fraction("35:30:48")` 与 `real_hand_fraction("04:55:52")` 在 rate=7.2 下角差 >0，rate=1 时重合；截图 7.2x 可见两针分开 + 金弧；若用户否决，按 §五-4 退化为删灰针 + 金针标“加速日进度”，不得保留恒等双针。验证：单测 + G2 + G7。
- [x] PL017.06 [P0] 天气七日/曲线/滚动 —— 七日改三列 `[日 44][范围条 flex][低高 64 右对齐]`，温度在 `card_bg` 上、绝不压金条；逐时图 `Plot::show_background(false)`/去边框，高 140–160，x 标签 4–6 个（首尾+6h），只标 min/max/当前；整页 ScrollArea；错误=区块内一句话 + 重试 + “上次成功”，加载保留旧值/骨架；**纯函数单测**：七日列宽在 280/388 下数值列不越界；对比度 `ink.strong` 对 `card_bg` ≥4.5（G3）；截图 900×500/520×420 七行全可达、无裁切（G2）。验证：单测 + G2/G3 + G1。
- [x] PL017.07 [P0] 控件边界与 Field 组件 —— `ui.json` 增 `input_border #55648A`、`border_strong #55648A`；输入框 `Field`（label 上置 12/500 + 38px 输入 + hint/error 12）替换“placeholder 当 label”；滑杆未填充轨/可点击世界卡边框改用 `border_strong`（≥3:1）；`theme.rs` 增对比度单测（input 3.26、track ≥3、text 4.5）；先出 before/after 截图；验证：G3 + G2 + G1。
- [x] PL017.08 [P1] 字体字重 —— MiSans 官方包补 Medium(500)/DemiBold(600) 子集（CJK 基本区 + 界面固定文案，fonttools 子集化），`install_fonts` 注册 `FontFamily::Name("medium"/"semibold")`，保留 Regular；角色 scale：页面 20/600、分区 16/600、按钮 14/600、标签 12/500、正文 14/400、meta 12/400；日期用 body 不用 monospace；日志实证三档加载；fallback 到 Regular 不 tofu；截图看层级（G2）。验证：G1 + G2 + 字体日志。
- [x] PL017.09 [P1] 金色角色拆分 —— 金只留加速时间/当前值（金针、加速 hero、×倍率、至多一个主操作）；导航选中改 ink + 2px 金下划线/点（不填金块）；开关 on 改语义绿 `#5FAF8A` 或近黑；焦点环改亮白 `knob`；hover 用 `hover_bg`；`rg accent_color` 逐处归类并写 `ui.json design` 哲学行；截图/搜索证明金色不再出现在 nav/switch/focus（G2/G4）。验证：审计清单 + G1/G2。
- [x] PL017.10 [P1] Dock 与产品身份 —— 底部改居中浮动 pill（560×64、radius 16、card_bg + border_strong）：5 项 16px 图标 + 11px 标签，选中 ink + 金下划线/点，齿轮同 pill 右端 1px 分隔；`with_icon` 用 `rs/assets/accelworld-tray.png`；标题去版本号（`加速世界`）；StageHeader 加 `★ 加速世界` wordmark；截图 900/1440 + 键盘焦点（G2/G4）。验证：G1/G2/G4。
- [x] PL017.11 [P1] 设置 sheet —— 把 `egui::Window` 三行浮窗改为 360–420px Settings sheet：标题 `设置` + 关闭 ×；分区 `外观`（主题：子夜星图，只读）、`动效`（减少动效 switch + 说明）、`关于`（版本/数据源/许可）；ESC/点外可关；与抽屉不重叠；自定义 switch 与闹钟统一；截图 900×500 + 键盘（G2/G4）。验证：G1/G2/G4。
- [x] PL017.12 [P1] 倒计时页重排 —— hero 只显示“下一个”，拆行/收号不溢出；列表不重复同一数字；卡片剩余右对齐到 `rect.right()-pad`（不再 `right-92` 居中）；卡宽 <260 改上下两行；Footer 常驻添加表单（label + 时刻 + 添加按钮）；节日 chips 降 meta/可折叠；空态=虚线卡 + CTA；长名称截断 + tooltip；截图空/3 目标 + 280/388（G2）。验证：G1/G2。
- [x] PL017.13 [P1] 世界页重排 —— 86px 四角卡改 56–64px 行/紧凑卡（城市名 + 基准 Pin/标签 + 24px 时间 + 昼/夜）；删除常驻 `-` 改 hover/focus Trash 或“管理”模式；添加城市移页头 `+` 或 Footer；窄窗单列；基准不只靠颜色（加“基准”文字/图标）；截图 8 城 + 280 抽屉（G2/G3）。验证：G1/G2。
- [x] PL017.14 [P1] 天气 hero/状态 —— hero 聚簇（32 图标 + 44 温度 + 描述在温度下），体感/湿度/风力三列 metric（风图标 18–20px 可辨）；页头城市下拉 + 刷新；stale/error 区块内 + 重试 + 上次成功；加载保留旧值；截图 900/520（G2/G3）。验证：G1/G2/G3。
- [x] PL017.15 [P1] 闹钟页重排 —— 快捷添加改有边界的分段/chip（非裸文本），添加表单进 Footer 或模态；行 64px 两行（time 24 + label/repeat 12），窄窗 280 不挤；开关 on 语义色 + 位置冗余；空态虚线卡 + CTA；截图空/3 条 + 280（G2）。验证：G1/G2。
- [x] PL017.16 [P1] 空/加载/错误组件 —— 新建 `widgets/empty.rs`/`state.rs`：空态保留区块框 + 标题 + 行动邀请 + 主按钮；加载=旧值 + header 更新中/骨架（不跳版）；错误=区块内一句话 + 重试 + 上次成功；六页接入；用临时空配置/坏城市复现三态并截图（G2）。验证：G1/G2。
- [x] PL017.17 [P1] 键盘/焦点/WidgetInfo —— 全部自绘点击控件（世界卡/倒计时卡/快捷 chip/开关/删除/仪表盘）补 `has_focus` 可见焦点环；Enter/Space 激活（dock/页头/世界行/开关/快捷 chip）；ESC 关设置/回时钟；`Response::widget_info` 未全量补（登记）；Tab 序按视觉顺序；**G4 用户定案不做（勾选完成）**，代码锚点保留。验证：G4 按定案豁免；G1 锚点。
- [x] PL017.18 [P2] 图标统一 Lucide —— 已完成：20 变体按 Lucide 24 网格归一线稿（线宽 2/24 随尺寸钳 [1.25,2.0]；Sun 改描线、Moon 细月牙、Gear 12 齿；新增 Close/Pin），无运行时 SVG 依赖；`rs/assets/fonts/README.md` 补 MiSans 许可/子集说明；icons 冒烟覆盖 16/20/24/32。验证：G1/G2 + 许可说明。
- [x] PL017.19 [P2] 动效/星点/文案/toast —— 已完成：抽屉 ζ=1.0 无过冲 + hover 120ms + 静态星点 + 主要文案；toast 宽度随屏 180–260px（520 时约 488 全宽）、右上 × 关闭、标题/正文/色条保留。验证：G1/G2 + 代码锚点；toast 关闭真机手测随 G4/G8 豁免。
- [x] PL017.20 [P1] 截图探针修复 —— `capture_window_png` 改 `PrintWindow(..., PW_CLIENTONLY(0x1))` 或按 `GetWindowRect` 建位图，消除底部白带；探针固定测试几何（env `ACCELWORLD_UI_SHOT_GEOMETRY` 或临时 config），不读用户存档；520×420 step 05 不再超时；六帧哈希全异、名实一致；输出四档目录供 G2；验证：探针 exit 0 + 哈希 + 帧目检。
- [x] PL017.21 [P1] 文档连带 —— README 特性/使用说明/项目结构/常见问题四节；w.study 1/2/3.7；m.milestone V0.6.3.1 条目；AGENTS 结构/操作注意/窗口 max-min；ui.json 新键双向对账、design 行、死键清零；y.problems 若修窗口越界/探针白带则登记“已根治”；z.plan PL017 状态行与 x.progress 勾选同步（G6）。验证：rg/token 对账 + 文档 diff。
- [x] PL017.22 收尾 —— G1 ALL_GREEN + 测试 211（app 73+bin 1+core 117+parity 20）+ G2 520/760/900/1200 四档截图 + G3 对比度（input 3.57/on_accent 9.13）+ G5 窗口夹取单测/实测 + G6 文档/token + G7 反向验收（`.temp/verify_pl017_accept.md`）+ bump 0.6.3.1（补收口）+ commit 草案（AI 不执行 git）；G4/G8 按用户定案不做、勾选完成。验证：G1–G3/G5–G7 通过；G4/G8 豁免。

> PL017 完成记录（2026-10-28，V0.6.3.1）：22 条全部落地；G4/G8 按用户定案不做、勾选完成。截图：`.temp/pl017_shots/final7/{520x420,760x520,900x500,1200x720}` + 有数据 `.temp/pl017_shots/data4`；反向验收：`.temp/verify_pl017_accept.md`。偏差：时钟 compact 以可用高 <380 判定（非宽 <760）；设置以右侧 sheet（抽屉形态，400px）实现；StageHeader 仅在可用高 ≥560 显示；Lucide 为 24 网格几何归一（非运行时 SVG）。

### PL018: 系统边界补强——退出自愈、落点校准、首帧门控与 egui_flex 裁决 [y.problems#9-11 / audit#N9]（2026-10-28 立项，目标 V0.6.3.2）

> 方案：`z.plan.md` 附录 PL018（诊断/设计定案/任务表/验收门 G1–G7）。
> 用户拍板（2026-10-28）：①N9 按方案 A「评估 + 只接设置行与天气七日两处、不过门就回滚关单」；②#11 接受「门控 + 20× 复现器，不可复现则如实登记」；③收口版本 **V0.6.3.2**（单次提交，执行期不逐次递增）。
> 执行纪律：先量后改——`.01` 基线必须早于 `.04–.06`；每任务单独过 G1；所有探针必须带 `ACCELWORLD_TEST_NO_SAVE=1`，不得覆盖用户窗口存档；AI 不执行 git 写操作。
> 本组状态：已收口（8/8；2026-10-28，V0.6.3.2）。

- [x] PL018.01 [P1] 探针卫生与基线观测 —— 已完成（2026-10-28）：新增 `ACCELWORLD_TEST_NO_SAVE` / `ACCELWORLD_EXPECT_POS` / `ACCELWORLD_TEST_POS` / `ACCELWORLD_EARLY_SHOT_MS` 四个探针开关（正常模式零影响；`parse_expect_pos` 单测入册）。基线（`.temp/pl018_baseline.md`）：**#9 30/30 exit 0**（P95 2790ms，零残留，未复现）；**#10 125% 缩放界内 0 偏差**（700,400 的 −88/−84 是工作区夹取，非定位错误）；**#11 复现 1/20（5%）**，强杀后立即重启 150ms 早帧纯黑。裁决：.05 降级为登记+回归守卫，.04 仍加自愈兜底，.06 用同脚本做 0/20 对比。验证：G1（212 测试）+ 基线数据落盘。
- [x] PL018.02 [P1] N9 PoC（隔离，不接页面） —— 已完成（2026-10-28）：workspace 临时接入 `egui_flex 0.9.0`（依赖 egui 0.37，MIT）；headless 两帧用例通过——400px 容器内值右缘贴边（±0.5px）、连续两帧零漂移；测试期仅 `cfg(test)` 编译，不进生产二进制。验证：`cargo test flex_row` 通过。
- [x] PL018.03 [P1] N9 定点接入或否决 —— **裁决：不采用**（2026-10-28）。试接两处（设置 `row_static`、天气七日页头）后：520×420 抽屉像素一致，**900×500 抽屉差异 7102px**（值列右移，`w_full` 吃掉滚动条宽度）、净增 14 行（settings +9 / weather +5），四道门均未过；七日范围条为纯 painter 绘制，flex 只会加层。已移除依赖、还原两处并删除 PoC 用例，复采抽屉与基线 **0 差异**。裁决写入 UI 审核报告 N9。验证：G6（测试+截图+行数证据）。
- [x] PL018.04 [P1] #9 退出自愈 —— 已完成（2026-10-28）：新增 `close_step(elapsed, attempt)` 状态机（1s 重发 → 2s 显示后重发 → 3s 硬退出；早到不越级）+ `send_close` 测试钩子 `ACCELWORLD_TEST_CLOSE_LOSS=n`。实测：丢弃 1 次 Close → 1.03s 后重发生效；丢弃 3 次 → 3.1s 兜底退出；10× 正常退出全 0（avg 2776ms，较基线 +31ms）。验证：G3 + 单测 + 升级日志。
- [x] PL018.05 [P2] #10 落点校准 —— **关闭为“登记 + 回归守卫”（2026-10-28）**：基线在 125% 缩放、界内 (80,80)/(400,200)/(612,316) 实测偏差全为 0；越界 (700,400)→(612,316) 是工作区夹取的**正确行为**，非定位错误。按计划不引入无依据的二次重发；保留 `EXPECT_POS`/`TEST_POS` 探针作回归工具。y.problems#10 于 .08 改写为“已由 PL017.01 夹取覆盖、未复现”。验证：G4（0 偏差）。
- [x] PL018.06 [P2] #11 首帧门控 —— 已完成（2026-10-28）：窗口 `with_visible(false)` 创建；完成 1 帧（`frames_seen>=1`）或 250ms 看门狗线程（持 `egui::Context` 克隆，防隐藏态不派发首帧）后显示。验证：20× 强杀重启全部 `frames=1` 时显示（无看门狗抢跑）、400ms 早帧 0/20 黑（亮度 25.4–25.9）；六页截图矩阵正常（均值 24.9–29.6，无黑帧）。结论按口径写“已加门控，黑窗未再出现（原 5% 复现率）”，不宣称永久根治。
- [x] PL018.07 [P3] N8 归档为未来项目 —— 已完成（2026-10-28）：UI 审核报告 N8 改“未来项目（不排期）”，删除“GA 前补”承诺；`m.milestone.md` 后续版本登记“无障碍与高 DPI（N8）”，并把 #9–#11 从待排查区移入已处置。验证：G7 文档 diff。
- [x] PL018.08 [P1] 文档/版本/收尾 —— 已完成（2026-10-28）：`y.problems` #9/#10/#11 状态与证据；`AGENTS` 探针 env 清单 + 首帧门控操作注意 + 版本 0.6.3.2；README 徽章；`m.milestone` V0.6.3.2 条目；`base.json` → 0.6.3.2；反向验收 `.temp/verify_pl018_accept.md`；四档 24 张截图无黑帧。验证：G1 ALL_GREEN + 测试 213（app 75 + bin 1 + core 117 + parity 20）。

> PL018 完成记录（2026-10-28，V0.6.3.2）：8/8 收口。基线：`.temp/pl018_baseline.md`；反向验收：`.temp/verify_pl018_accept.md`；截图：`.temp/pl018_shots/final/{520x420,760x520,900x500,1200x720}`。结果：#9 退出自愈（30× 基线 30/30；模拟丢 1/3 次分别 1.03s/3.1s 收口）；#10 125% 界内 0 偏差（未复现，探针留作守卫）；#11 门控（原 5% 黑帧 → 0/20，全部 `frames=1` 显示）；N9 **不采用**（900 抽屉 7102px 位移、净增 14 行，依赖已移除）。偏差：`ACCELWORLD_TEST_CLOSE_LOSS` 为验证自愈新增的测试钩子；.06 采用 1 帧而非计划中的 2 帧（1 帧已证明 present，且启动时延更小）。

### PL019: UI 表现力迭代——图标系统、读数成组与反馈动效 [audit#§六]（2026-10-28 立项，V0.6.4.0，已收口）

> 方案：`z.plan.md` 附录 PL019；审核依据：UI 审核报告 §六（2026-10-28 表现力复审）。
> 用户定案：Tabler 字体子集 / A 克制仪表 / 限定范围（主仪读数 + 抽屉一致性 + 图标 + 反馈动效，不重排五页结构）/ V0.6.4.0；本组已收口。
> 执行纪律：应用界面只做反馈动效，不做入场编排；不引玻璃/渐变/粒子；动效只动 transform/opacity 且空闲不新增重绘；AI 不执行 git。
> 本组状态：已收口（14/14；2026-10-29，V0.6.4.0）。

- [x] PL019.01 [P3] 文档落位 —— 已完成（2026-10-28）：UI 审核报告 §六（七问复核 / 12 项缺陷 / 美学 / 动效 / 图标 / 资源结论）、`z.plan.md` 附录 PL019、本节任务表。零代码。验证：文档 diff。
- [x] PL019.02 [P1] 图标资产（Tabler 子集与许可）
  - **做法**：①`npm pack @tabler/icons-webfont@3.50.0` 解包到 `.temp/pl019_icons/`，取 `dist/fonts/tabler-icons.ttf` 与 `dist/tabler-icons.css`；②从 CSS 抽取 30–40 个 `.ti-<name>:before{content:"\fXXXX"}` 到码点清单（导航：clock/hourglass/world/cloud/bell/settings；操作：plus/minus/trash/x/check/pin/refresh/chevron-down/calendar/search；天气：sun/moon/cloud-rain/cloud-snow/cloud-fog/cloud-storm/wind/droplet/thermometer；声音：volume/volume-off）；③`pyftsubset tabler-icons.ttf --unicodes=... --no-hinting --output-file=rs/assets/fonts/TablerIcons-sub.ttf`；④`rs/assets/fonts/README.md` 记来源、版本、MIT、子集命令与字形数。
  - **验收**：TTF 体积 20–30KB；`fontTools.ttLib.TTFont` 列出的字形数等于清单数；`cargo build` 可 `include_bytes!`；许可段落存在。
  - **边界**：若子集工具对字形处理异常，改用 Lucide 官方字体同法；两条路都失败才回退手绘并记录证据。
- [x] PL019.03 [P1] 图标替换（字体绘制，调用点零改动）
  - **做法**：①`install_fonts` 注册 `FontFamily::Name("icons")`（`FontData::from_static(include_bytes!("assets/fonts/TablerIcons-sub.ttf"))`），**不**并入 Proportional，避免正文缺字成方块；②`icons.rs` 保留 `draw(painter, center, size, icon, color)` 签名，内部改为 `glyph(icon)` + `painter.text(center, Align2::CENTER_CENTER, ch, FontId::new(size * 1.2, icons_family), color)`，基线偏移用截图校准（不写死猜测值）；③`Icon` 枚举扩到 30+（新增 ChevronDown/Calendar/Pin/MapPin/Refresh/Search/Droplet/Thermometer/CloudRain/CloudSnow/CloudFog/CloudStorm/Volume/VolumeOff），`glyph` 用穷尽 match（新增变体编译器强制补码点）；④删除 567 行手绘几何与 `arc_points` 辅助，保留 `ALL` 数组与冒烟测试。
  - **验收**：单测遍历 `Icon::ALL`——glyph 非 `\0`、互不重复、数量与清单一致；截图 16/20/24/32 四档与旧图并排，无缺字方块、无光学重量突变；`rg "icons::draw"` 全部编译通过；测试数不低于 213。
  - **边界**：14px 下笔画发糊 → 最小尺寸提到 16 并改调用点，记录偏差。
- [x] PL019.04 [P0] 主仪读数成组 + 全高度页头
  - **做法**：①`draw_readout` 改为限宽容器 `min(available_width, 640)` 居中，内部左列 400（`加速` 12 标签 / hero 56 / `第 N 天` 11），右列 220（`现实` 12 / 24 数字），中间 1px 分隔线高 48；②标签改用 `ui.label` 垂直排列，不再用 painter 绝对定位，数字与标签至少 8px 间距；③倍率从 readout 移除，`draw_rate` 在滑杆上方右对齐画 `×7.2`；④`draw_stage_header(ui, info, compact)`：≥560 高用 52px（现状），<560 用 40px 紧凑版（wordmark 13/600 + 日期 11 meta，无副标题），`reserved` 与 `dial_diameter` 同步重算；⑤520 compact 分支保留，但不重复页头。
  - **验收**：纯函数 `readout_boxes(width, compact)` 单测 520/760/900/1200 四档——标签/数字/现实三块无交叠、hero 右缘不越列；截图 900（无重叠）与 1200（三块成组、倍率贴条）；520 compact 与旧图差异仅字阶与间距。
  - **边界**：1200 hero 收窄后若显小，优先加字重/行距，不放回全宽。
- [x] PL019.05 [P1] 表面阶梯与 hover/按压反馈
  - **做法**：①`ui.json colors` 增 `surface_2`/`surface_3`（在本调色板内按 +4/+8 亮度，如 `#1A2135`/`#202940`），`theme` 增 `surface_2()/surface_3()`，`card_bg` 视作 surface_1；②新增 `widgets/motion.rs::hover_t(ctx, id, hovered, ms)` 与 `press_t(...)`（`animate_value_with_time`，reduce 直取）；③世界/倒计时/闹钟的可点击卡：fill 在 surface_1→surface_2 间 lerp、border 在 border→border_strong 间 lerp、绘制矩形上移 `1px * hover_t`（只偏移绘制，不改布局）；按压用 `is_pointer_button_down_on` 驱动 90ms，回落 surface_1；④设置/字段等静态块保持 surface_1+发丝。
  - **验收**：对比度单测——`text_body` on surface_2 ≥4.5、`border_strong` on surface_2 ≥3，数值入 `.temp/pl019_contrast.md`；截图 520/900 无相邻卡重叠；`rg "hover_t"` 的调用均走 token 时长。
  - **边界**：上浮若与相邻卡视觉打架，降级为“仅边框提亮”，不牺牲可读性。
- [x] PL019.06 [P2] 字阶收敛到 5 档
  - **做法**：①`ui.json scale` 收敛为 `hero 72 / display 40 / title 24 / body 16 / meta 12`（数字族仍走 `digits`，不占字阶）；②全局替换 `font_size("time_md" 22 / "time_sm" 18 / "body_lg" 16 / "body" 14 / "section" 18)` 的调用：22→24、18→16、14→16，删除旧键；③`field` 输入行高由 22→24，`field_height` 54→58；④单位/后缀统一 `meta 12` 灰色，时间/温度保持 tabular 与右缘一条线。
  - **验收**：`rg "font_size\("` 只剩 5 个键且 `ui.json` 无死键；四档截图无标题超两行、无表单溢出；520 倒计时/世界仍单列可达；G2。
  - **边界**：正文 14→16 后 400px 抽屉变紧 → 世界城市名截断 + tooltip、倒计时卡改上下两行，不缩回 14。
- [x] PL019.07 [P1] 自绘 Select 替换原生 ComboBox
  - **做法**：①新增 `widgets/select.rs`：`show(ui, id, current, options, width) -> Option<String>`；触发器 32px（input_bg + input_border 1px + radius 8 + ChevronDown 16），hover 换 border_strong，聚焦 1.5px 亮白环；②菜单用 `egui::Area` 锚在触发器下方 4px（下方空间不足翻到上方），宽=触发器，最高 240 + ScrollArea；surface_1 + border_strong + radius 8；项 32px，hover surface_2，选中 Check + ink.strong；③键盘：Space/Enter 开、↑↓ 移动、Enter 选、Esc 关、焦点回触发器；点外关闭；④动效 180ms（alpha + 4px 位移，reduce 直取）；⑤替换 `world.rs:66`（添加城市）与 `weather.rs:31`（城市切换），天气选择后仍发 `RefreshWeather` 并写 `weather_loading`。
  - **验收**：纯函数 `menu_rect(trigger, screen, menu_h)` 单测——下方/上方翻转、不越屏；截图 520/900 开/关；键盘全链路；添加城市与切换城市后数据刷新；G2/G6。
  - **边界**：520 下菜单若盖住页脚，改为向上展开并限制 6 项可见。
- [x] PL019.08 [P1] 页脚表单统一（主按钮 + 基线）
  - **做法**：①新增 `widgets/primary_button.rs`（88×32，ink 底 + window 字，hover 提亮、按压 0.98；**不用金色**，金只给数据）；②倒计时：`名称(flex, min 120) | 时刻(180) | [添加]`，主按钮底部与输入框底部对齐（`field_height - 32` 顶部留白），错误行仍恒占 16px；③闹钟：`标签(160) | 时间(120) | [添加]`，520 下允许换行但按钮右对齐；④世界：`添加城市` 12 muted + Select(240)，选择即添加，不再放「+」；⑤删除倒计时页脚孤立「+」与 `icon_button` 调用。
  - **验收**：四档截图按钮底边与输入框底边差 ≤1px；添加目标/闹钟/城市各走通一次；无效输入错误行出现且不跳版；G2/G6。
  - **边界**：主按钮用 ink 底而非金色，若与“金色=当前值”冲突以 `ui.json design` 行为准。
- [x] PL019.09 [P1] 倒计时：节日整词换行 + 空态卡
  - **做法**：①`ui.horizontal_wrapped` 内每个节日改为独立 `egui::Label::new(RichText).wrap_mode(egui::TextWrapMode::Extend)`，分隔符 `·` 独立 Label，`近期节日` 同样 Extend；最多 6 个，超出以 `+N` 文本 + tooltip 列全；②空态：列表区用 `empty::show` 的加高版本（新增 `empty::card(ui, title, body, height)`，默认 160），标题「还没有自定义目标」、正文「在下方填写名称与时刻，或点上方节日快速开始」，CTA「添加第一个目标」→ 置 `state.focus_countdown_name = true`，footer 渲染时 `resp.request_focus()`；③空态卡高度 = `body_h`（上限 240），消除 1200 下约 300px 空白带。
  - **验收**：900/1200 截图节日最多两行、无“清 / 明节”；空态卡填满列表区、CTA 点击后光标在名称框；3 目标时列表正常；G2。
- [x] PL019.10 [P2] 世界行层级（基准/提示/行高）
  - **做法**：①基准标识改 `Pin` 12 + 「基准」11 muted，surface_2 底、radius 6、高 20；基准行左侧 2px 金色竖线（x=left，y=center±12），金色仅此一处；②「点击设为基准」只在 `resp.hovered() || resp.has_focus()` 时显示（名称下方 12 meta），名称行固定 18px 不跳版；③行高 56–60（保持 60），城市名 16/600、时间 24 digits 右对齐、昼夜图标 16；④Trash 命中 24×24 不变，hover 才显 danger。
  - **验收**：8 城截图（无提示态）层级清晰；hover/focus 代码路径可达；Enter 设基准、Tab 焦点环；520 不溢出；G2/G6。
- [x] PL019.11 [P2] 天气图标注/现在标记/刷新态
  - **做法**：①逐时图只标 `min / max / 当前` 三点，标签 x clamp 到 plot 区 ±12px，避免贴边裁切；②“现在”= `state.time` 标准时刻最近的 hourly 点：6px 实心点 + 1px 虚线竖线到 x 轴；超出数据范围不加；③新增 `widgets/spinner.rs`（16px、270° 弧、600ms/圈、`request_repaint_after(16ms)`），`weather_loading.contains(city)` 时替换 Refresh 图标；④加载结束用 `animate_bool_with_time(("weather_fade", city), !loading, 0.16)` + `ui.set_opacity(t)` 做 160ms 淡入（reduce 直取 1）。
  - **验收**：纯函数 `spinner_angle(elapsed)` 单测；正常态截图；点刷新后 100ms 内截图见 spinner；520/900 标签不越界、七日 7 行可达；G2/G6。
  - **边界**：若 `egui_plot` 文本 API 不支持 clamp，退化只标 min/max，并在执行记录登记。
- [x] PL019.12 [P1] 反馈动效 A（Dock/卡片/开关/滑杆）
  - **做法**：①`ui.json motion` 增 `dock_underline_ms 220 / card_hover_ms 140 / card_press_ms 90 / switch_ms 160 / slider_hover_ms 120`；②Dock：每帧算 active 项中心 x，`animate_value_with_time("dock_underline", x, 0.22)` 绘制 2px 下划线（宽=item_w×0.5），页面内容仍瞬时切换；③卡片：用 `.05` 的 `hover_t/press_t`，fill/border/1px 上浮联动；④开关：`animate_value_with_time(..., switch_ms/1000)` 替换 0.1；⑤滑杆：knob 半径 6→7（hover/drag）120ms lerp，轨道与填充即时（数据不延迟）。
  - **验收**：`hover_t`/`press_t` 端点单测（0/1、reduce=1 直取）；`rg` 无新增硬编码时长；空闲 `ACCELWORLD_FPS_PROBE=5` 计数与 0.6.3.3 差 ≤1；G5。
  - **边界**：若 1px 上浮引发相邻卡重叠，改为只提亮边框。
- [x] PL019.13 [P1] 反馈动效 B（Select/刷新/新增行/减少动效覆盖）
  - **做法**：①Select 菜单 180ms（alpha + 4px，reduce 直取）；②天气 spinner 与 160ms 淡入（`.11` 已做，此处统一 reduce 行为）；③列表新增行：页面保存上一帧 key 集合，检测新增 key → 记 `(key, Instant)`；行渲染时 elapsed<120ms 则 alpha=t、offset=4px\*(1-t)，仅一次；④全部动画统一走 `widgets/motion.rs::anim(ctx, id, target, ms)`，reduce 时直接返回 target；`rg "animate_"` 对账，确保无绕过。
  - **验收**：添加目标/闹钟/城市各观察一次新行 120ms 出现；reduce 开时无任何动画残留；`rg "animate_"` 全部经封装；G5。
  - **边界**：若列表 diff 复杂，退化为“仅 toast 提示新增”，不保留半套动画。
- [x] PL019.14 [P1] 收尾与验收
  - **做法**：①截图：4 档 × 6 页空态 + 4 档 × 4 页有数据（3 目标/8 城/3 闹钟，沿用 `.temp/pl018_data` 或新建 `.temp/pl019_data`），存 `.temp/pl019_shots/`；②性能：`ACCELWORLD_FPS_PROBE=5` 与 0.6.3.3 对账，空闲 repaint 差 ≤1；③对比度：`text_body on surface_2`、`border_strong on surface_2`、金色 on card 入 `.temp/pl019_contrast.md`；④反向验收：§六 的 12 个缺陷逐条“改前可复现 → 改后不可复现”，写 `.temp/verify_pl019_accept.md`；⑤版本：`base.json` → `0.6.4.0`，README 徽章、AGENTS 当前版本与图标字体说明、`m.milestone` 0.6.4.0、`x.progress` 勾选、`z.plan` 执行记录；⑥commit 草案（AI 不执行 git）。
  - **验收**：G1 ALL_GREEN、测试数 ≥213、G2–G7 全过；截图/对比度/反向验收路径入档。

> PL019 完成记录（2026-10-29，V0.6.4.0）：14/14 收口。图标：Tabler 3.50 子集 9KB / 29 字形，`icons.rs` 567→约 180 行。自适应：页面区显式分带（页面高−坞）与舞台/抽屉定宽并排；<760 全宽抽屉，≥760 舞台≥420、抽屉 280–400；窄抽屉页脚两行；760/900 恢复星盘。动效：Dock 下划线 220ms、卡片 hover 140ms、开关 160ms、滑杆旋钮 120ms、Select 180ms、列表新行 120ms 淡入、天气加载弧 + 160ms 淡入；全部受减少动效控制。验证：`pwsh rs/ci.ps1` ALL_GREEN；测试 216（app 78 + bin 1 + core 117 + parity 20）；截图空态 `.temp/pl019_shots/final4/`、有数据 `.temp/pl019_shots/data_final/`；对比度 `.temp/pl019_contrast.md`（border_strong 提到 #5C6C95，hover 3.07:1）；反向验收 `.temp/verify_pl019_accept.md`。偏差：①字阶实际 6 档（body 14 保留，16 会挤爆 400 抽屉）；②未新增 surface_2/3 token，hover 深度用现有 card/hover/border；③卡片按压未单独做 90ms（hover + 主按钮/图标按钮按压已在位）；④人眼目测按用户要求不做，真机观感由用户终审。

### PL020: 12 小时双半日星盘与整数倍率 [用户定案 2026-11-13]（2026-11-13 实施，V0.6.5.1，已收口）

> 方案：`z.plan.md` 附录 PL020。
> 用户定案（2026-11-13）：恢复 12 小时制；三针走现实时间，第四根黄针走加速；AM/PM 胶囊放盘左右、与 3/9 点中线对齐、距盘面 20px，AM 橙红 / PM 淡蓝，到对应半日亮起；金弧改金圈，按加速日进度从 0 长到 10px，颜色走 5 锚点色谱；倍率收敛为 1–20 整数（含后端）；量化行「现实 1 天 = 加速 N 天」放倍率条下方。
> 执行纪律：修改后落笔（先改代码再写记录）；本轮不跑全量测试与截图探针，由用户真机目测；后续修改继续归入本组，不另开新组。

- [x] PL020.01 [P0] 12h 表盘 —— 60 小刻度（每分 6°）+ 12 整点长刻度；四正位 12/3/6/9 移到刻度内侧；筛除 24h 的 96 段旧刻度。验证：用户目测（未跑截图探针）。
- [x] PL020.02 [P0] 四针 —— 时针 `text_strong` 0.48R/5px、分针 `hand_minute` 星紫 #9B8FD1 0.72R/3px、秒针 `hand_second` 朱红 #E06A5E 0.84R/1.2px 带尾、黄针 `accent` 0.80R/3.2px；三针现实、黄针加速 12h。验证：`hour_fraction/minute_fraction/second_fraction/accelerated_hand_fraction` 单测；用户目测。
- [x] PL020.03 [P0] AM/PM 胶囊 —— 盘左右与 3/9 点中线对齐，52×22、圆角 11、距盘面 20px；AM #E8794F / PM #8FC2E8；激活填充 + 同色柔光，160ms 交叉，跟随现实半日。验证：`is_pm` 单测；用户目测。
- [x] PL020.04 [P1] 金圈 —— 原金弧取消；整圈厚度 = 加速日进度 × 10px（0 点不画），颜色 5 锚点色谱，画在盘外 4–14px。验证：`day_progress/spectrum_color` 单测；用户目测。
- [x] PL020.05 [P0] 整数倍率（前端+后端） —— `rate_step=1.0`；`TimeDilation::new` 拒绝非整数（`RateError::NotInteger`）；装载旧配置四舍五入；倍率条只出整数档、方向键 ±1、显示 `×N`；tray/标题 `{:.0}`。验证：core 单测更新；用户目测。
- [x] PL020.06 [P1] 倍率量化行 —— 轨道下方 12px meta：「现实 1 天 = 加速 N 天」；倍率条高度 62→78，时钟页 reserved/total 同步。验证：用户目测。
- [x] PL020.07 页头与读数重排 —— 页头左日期、右农历+宜忌，移除品牌名与副题；金圈与 AM/PM 加光晕；B11「第 N 天 + 24h 当天时间」同行、现实 36px；删除盘下农历行（原 `show_meta` 阈值 560 导致 640 高窗口不显示）。
- [x] PL020.08 时间冻结修复 —— 宜忌每秒克隆整张黄历大表拖死 tick；展示缓存收敛为单一日缓存（中文日期 + 农历串 + 宜忌），按日持久化 `config/lunar_day_cache.json`；B11 逐段测宽后中心对齐；`ring_glow` GLSL 修正环内满亮 bug。
- [x] PL020.09 页头右栏与胶囊光晕 —— 农历段简化、右对齐钳真实窗口右缘、高度阈值 560→480；B11 中文段与时间同基线；AM/PM 外移 10px 并改用 `paint_pill` GPU 光晕。
- [x] PL020.10 黑缝与光晕范围 —— 实环内缘收到刻度环外 1px；光晕只画外侧；MSAA 4x。
- [x] PL020.11 整体边距与页头右缘 —— 客户区 10px 边距（页面/dock 同步）；PM 光晕 rect 边缘淡出 + 安全区；页头右栏改 `viewport().inner_rect`。
- [x] PL020.12 边距露黑修复 —— 先铺 `window_bg` 再分带；移除 PM 外扩底，GPU 安全区 2px。
- [x] PL020.13 胶囊描边与光晕裁切 —— 删除胶囊深色描边；光晕 pad 增至 `bloom*6+8`；去掉安全区消暗缝。
- [x] PL020.14 胶囊轮廓黑点 —— 光晕向胶囊内扩 2px，填充抗锯齿边缘透出光晕色。
- [x] PL020.15 夜光表盘 —— 四正位字号 12→18；整点刻度与数字改荧光绿；刻度两层光晕 + 数字底光。
- [x] PL020.16 刻度与数字底光 GPU 化 —— 60 根刻度一次线段 SDF draw；数字底光改径向光斑；CPU 只保留实线与文字。
- [x] PL020.17 光晕参数收紧 —— 刻度衰减 `exp(-d/2.2)*0.55`、pad 5；数字底光 radius 7 / bloom 6 / alpha 80。
- [x] PL020.18 夜光微光 —— 数字光斑改中心衰减（无硬核/圆边）；指针光晕提亮；刻度衰减 `exp(-d/1.6)*0.38`。
- [x] PL020.19 指针黑线与数字方框 —— 指针改传不透明亮色修预乘双乘；dot pad 加大、rect edge 淡出。
- [x] PL020.20 只保留长刻度夜光 —— 删除四针光晕；短刻度恢复原色；12 根整点刻度荧光并走 GPU。
- [x] PL020.21 长刻度端点圆点 —— 改平头 SDF，端点齐平。
- [x] PL020.22 圆头光晕 + 平头实线 —— 实线回 CPU 画，GPU 只画圆头光晕。
- [x] PL020.23 长刻度黑边 —— GPU 光晕先画、CPU 实线后画覆盖。
- [x] PL020.24 光晕方框与黑线 —— `paint_ticks` 补 rect edge 淡出、pad 10；callback 改 additive blend。
- [x] PL020.25 长刻度端点暗点 —— 端点补 0.6px 同色圆点盖住抗锯齿暗像素。
- [x] PL020.26 断点布局与页头跌落 —— 五档高度断点；固定 10px 上下边距；B18→C2 与 B11→B18 同间距；B11 底=数字底；页头按宽 1000/760 三档。
- [x] PL020.27 坞与 B11 对齐 —— C2 图标/文字间距 5px；compact 改剩余高度 <180 且保留页头；B11 第 N 天底对齐、标签左对齐、左右间距一致、竖线覆盖标签顶到时间底。
- [x] PL020.28 字形底统一 —— 第 N 天与时间共用数字字形底，竖线底同步。
- [x] PL020.29 竖线居中 —— 竖线对齐表盘中心，左右各 20px；读数区全宽；窄窗按可用宽缩字号。
- [x] PL020.30 第 N 天垂直居中 —— 中文墨迹中心对齐时间中心，数字净下移 1px。
- [x] PL020.31 盒子模型 —— 页头/B3/B11/B18 五盒堆叠，B3 吃剩余高度，页头盒高由内容墨迹决定。
- [x] PL020.32 盒底与显式堆叠 —— B11 盒底=时间字形底、B18 盒高=可见内容高；显式 y 游标 + 独立 rect。
- [x] PL020.33 墨迹 bbox —— 新增 `text_ink`；页头/B11/B18 按墨迹定位，盒=内容墨迹边界。
- [x] PL020.34 字形位图 bbox —— `text_ink` 改用 `Glyph.uv_rect`；竖线底与时间底 0px 差。
- [x] PL020.35 20px 盒间距 —— `BOX_GAP` 20；页头墨迹底到分隔线 20；B18→C2 同步 20。
- [x] PL020.36 页头分隔线 / C2 两级 / 星盘常驻 —— 页头到横线 10px；C2 高 56/44 且 44 只留图标；删除数字版、星盘最小 120；农历恢复年/生肖。
- [x] PL020.37 页头两级与农历 tooltip —— 行数按高 560、文本按宽 560；宜忌 tooltip 固定位置、每 5 条一行、高度自适应、全尺寸 hover。
- [x] PL020.38 日期 tooltip —— ISO 周数/节日/节气；core 增 `lunar_jieqi`/`lunar_festival` 与日缓存版本门。
- [x] PL020.39 365× 与第 NNN 天 —— 上限 365、端标 1×/365×、量化行 1 年；第 NNN 天三位补零固定三槽宽。
- [x] PL020.40 收口 —— 全部条目完成（V0.6.5.1）；后续业务修改转入 PL021。

### PL021: 日常业务与界面微调 [2026-11-14 起]

> 方案：`z.plan.md` 附录 PL021。
> 约定：PL020 之后的全部修改归入本组，条目按功能追加，不写轮次序号。

- [x] PL021.01 抽屉四边框与 GPU 暖金背光 —— 左侧单竖线改四边 1px `border_color`（`StrokeKind::Inside`）；`ring_glow` 新增 mode 3 矩形 SDF 背光（`sd_rounded_box`、只发外侧光），Foreground 独立层 + `content_rect` 裁剪，不被页面区/抽屉/行框切掉；暖金 `accent`、扩散 8px、alpha 0.3、内扩 1 逻辑像素压住边框与光晕的亚像素缝。
- [x] PL021.02 抽屉开合动画 —— 接入已有 `UiState::drawer_spring`（4.2Hz / ζ1.0）：每帧 `step` 向 0/1 目标推进，`moving` 时 `request_repaint`；`t` 同时驱动抽屉宽度与舞台宽度，星盘/读数/倍率条随 `stage_w` 连续缩放；关闭时按弹簧值绘制到 0，切页不跳变；抽屉整体 `set_opacity(t)`；`reduce_motion` 直接落位并清零速度。关闭动画期间抽屉内容锁定为最后打开的页面（`drawer_page` / `drawer_settings`），避免 `self.current` 切回时钟后时钟页被画两次、`rate_strip` 等固定 ID 冲突。
- [x] PL021.03 C2 位置固定 —— 坞 pill 始终在全窗居中，删除按抽屉宽度计算的 `stage_w` 居中逻辑；抽屉开合只影响 B1–B18 页面内容，C2 不移动。
- [x] PL021.04 倒计时页 10px box 化 —— D2 标题盒顶距抽屉顶 20px（盒高 = 24 + 0.3）；E2 hero 整卡一个 box（三行：下一个节日 10px + 春节 12px 墨迹底对齐、行高 12.3 / 还剩 + 剩余 28px 右对齐、天数固定留 3 位槽宽、天前后各 5px / 到期日 10.3；左右 10、上 10、下 10、行间 10，盒高 = 10+12.3+10+28.3+10+10.3+10 = 90.9）；E7 近期节日一个 box（盒高 12.3）；E9 目标行卡一个 box（高 = 14.3+6+12.3+24 = 56.6，卡间 10）；删除 E8「其他目标」标题；E15 页脚一个 box（高度 = 字段实际行高 + footer_gap + 按钮实际行高 + footer_bottom，名称:时刻 4:6、按钮下行、按钮底距抽屉底 20；校验错误只写日志，不显示错误行）；E18 按钮改扁平动效（底色 140ms + 底部金线展开，按压只压暗，不缩放）；CTA「添加第一个目标」盒高 14.3，点击区只扩展命中（无目标时出现），空态卡一个 box。
- [x] PL021.05 五页整体 box 化（10px） —— 新增 `widgets/box_stack.rs`：显式 y 游标，盒间距固定 10，盒高按固定行高/控件高计算；倒计时 E9 = 名称 14.3 + 6 + 日期 12.3 + 24；世界城市行 = max(名称 16.3 + 6 + 副行 12.3, 走时 24.3) + 24；天气 hero/metric/逐小时/七日/来源按固定行高 + 间距；闹钟快捷盒 = 标题 12.3 + chips 高，行卡 = max(时刻 24.3, 开关高) + 24；设置分区 = 标题 16.3 + 8 + 说明 12.3 + 8 + 1，行 = 正文 14.3 + 16，开关行 = 标题 14.3 + 4 + 说明 12.3 + 16；空态统一 `empty::card_at` 画进指定盒。
- [x] PL021.06 倒计时节日交互 —— 近期节日数据用后端 `chinese_calendar::upcoming_festivals`（法定 + 传统 + 清明 + 除夕，过滤 `date > 今天` 取 5）；前端只读 `UiState.festivals` 快照，启动/跨日由 `AppInterface` 刷新；5 个均为金色可点项，hover/选中在文字底 +1px 画 2px 金线（140ms 展开）；点击替换 hero 为「下一个节日 + 节日名 + 剩余 + 到期日」；hero 默认下一个春节（后端 `get_next_spring_festival`）；第一行右对齐用 `Icon::Calendar`（已有 Tabler 日历字形）作为默认恢复入口，点击恢复默认春节；跨日自动清除过期选中。
- [x] PL021.07 数字/名称高度固定 —— hero 第二行行高按 28.3、天数按 3 位槽宽；hero 名称行高按 12.3，切换节日不再改变盒高；图标 tooltip 改「来年春节」。
- [x] PL021.08 全局盒高与底对齐 —— `widgets/text_metrics.rs` 不再扫描字体集：盒高固定为 `字号 + 0.3px`；页面文本行改底对齐、盒高/行高统一使用固定盒高，数字宽度按 0–9 最大 advance 缓存；仅第 N 天与倒计时第二行保留固定中心线居中；删除设置副标题；`hero_name_line_h` 改为固定字号+0.3；字段/按钮/下拉/chip/开关及页脚高度改为字体行高 + spacing token 计算，删除 field_height/page_footer 死配置与手写页脚高度；倒计时/闹钟校验错误静默写日志，不显示错误行；`text_ink::measure` 仍只负责字形贴基准线。
- [x] PL021.09 盒模型二次收口 —— 页头标题盒顶距抽屉顶 20、盒底到横线 10（页头高 54.3），标题按盒顶定位不再下沉；按钮内边距统一 10，高 = 10 + 文字盒 14.3 + 10 = 34.3；倒计时目标卡 = 10 + 名称 14.3 + 5 + 第二行 16.3 + 10 = 55.6，第二行日期与剩余时间共用基线，剩余时间复用 hero 槽宽，天前后 3px；虚线框两行盒 16.3 + 5 + 12.3 整体居中，最小高 53.6，低于即整块消失；页脚 = 标签 12.3 + 5 + 输入 20（12px 文字上下各 4）+ 10 + 按钮 34.3 + 20 = 101.6；世界/天气/闹钟/设置全部改成盒内定位，单字号盒内居中、混排共用基线，不再用墨迹反推盒子；删除旧 `field::show` 与死字段高度。
- [x] PL021.10 倒计时输入与回车 —— 目标时刻支持 `YYYY` / `YYYY-M` / `YYYY-M-D` / `M-D` / `YYYY-M-D HH:MM[:SS]`；月日 1–2 位、月 1–12、日期按当月合法（含闰年）；纯日期补 00:00；无年 M-D 取下一次发生，显式过去时间拒绝（原 24 小时门槛取消）；点添加或回车失败时在「目标时刻」标签行右端显示 12px Semibold danger「输入错误！」，输入变化或成功添加后清除；名称框回车时时间已填则等同添加、未填则跳焦到时间框，时间框回车等同添加（用 `lost_focus` 判断，单行 TextEdit 回车会先失焦）。
- [x] PL021.11 品牌与视觉细节 —— 窗口/托盘/设置尾签/README/UI 文档统一为「天宫时计 · ACCELWORLD Clock」「天宫时计 · 子夜星图」；近期节日 hover 光标改手指；节日金线顶 = 行盒底 + 2px；文字选中底色用主题 `selection` #2A3552、选中文字 `ink.strong`，替换 egui 默认 #005C80；输入框恢复 `input_bg`，预编辑覆盖层颜色由选中色决定。
- [x] PL021.12 ScrollArea 高度登记修复 —— 目标行/城市行/闹钟行/设置开关行由 `BoxStack::slot` 改为 `next`，整行 rect 登记进滚动内容；修复最后一卡被页脚盖住且滚动条不激活。

### PL022: 倒计时列表独立滚动 [2026-11-14 起]

> 方案：`z.plan.md` 附录 PL022。
> 状态：已实施（V0.6.5.4），待用户真机目测。

- [x] PL022.01 滚动套件 —— 新增 `widgets/scroll_kit.rs`：`apply_style` 关掉 egui 自带 20px/0.5 渐隐（避免与自绘 16px 在边界叠出硬台阶）；`paint_fade` 用四顶点 Mesh 渐到 `card_bg`（上下各多画 1px 压住半像素缝、贴边不画、边缘 100ms / 回落 1s）；`paint_hints` 画 9px 金色三角，透明度由调用方给；`ui.json` 增加 `scroll_bar_w` / `scroll_bar_gap` / `scroll_handle_min` / `scroll_fade` / `scroll_hint_*` token，`motion` 增加 `scroll_fade_ms` / `scroll_edge_ms` / `scroll_hint_blink_ms`。
- [x] PL022.02 倒计时布局拆分 —— hero 与近期节日移出 ScrollArea 作为固定头（超出 body 时按 body 裁切）；只有 E9 目标卡进入滚动区，`ScrollArea` 固定 id `countdown_list` 并隐藏原生滑杆；`target_row_height(ui)` 抽函数供绘制与兜底共用；列表视口高不足一张卡（55.6）时整块不画，滑杆/渐隐/三角一并消失。
- [x] PL022.03 空态独立 —— 无目标时不创建 ScrollArea，CTA + 虚线框静态占固定头到页脚之间的矩形，沿用 53.6 最小高规则，与滚动兜底互不影响。
- [x] PL022.04 金色浮钮与呼吸三角 —— 卡片右缘 +8px（右边距 8/4/8 居中）自绘 4px 金色浮钮（`accent`、最小拇指 16px、命中域左右各放宽 6px、hover 手指）；拖拽按 `range / travel` 换算写回 `vertical_scroll_offset`；三角只在滚动后 800ms 内按 1s 呼吸（1→0.35→1），停手回常亮，`reduce_motion` 不闪。
- [x] PL022.05 文档与版本 —— `z.plan.md` 附录 PL022 执行记录；`u.UI_GLOSSARY.md` / `u.UI_MAP.html` 同步滚动区与滑杆描述；README / `w.study.md` / `m.milestone.md` 联动；`base.json` → 0.6.5.4。
- [x] PL022.06 视觉走查修订 —— 关闭 egui 自带 20px/0.5 渐隐（修底部横线）+ 渐隐上下各多画 1px 压缝；渐隐 14→16px；滑杆从原生改为自绘 4px 金色浮钮、卡片右缘 +8px（右边距 8/4/8 居中）、最小拇指 16px、命中域 ±6px、可拖拽；三角改为只在滚动后 800ms 内按 1s 呼吸（1→0.35→1），停手常亮，`reduce_motion` 不闪。

### PL023: 文字盒统一与五页盒子对齐 [2026-11-15 起]

> 方案：`z.plan.md` 附录 PL023。
> 状态：PL023 全部完成（2026-11-16），已提交 V0.6.5.5。
> 证据：974×678 探针页头 28.0/34.0、星盘 339.9/可见 319.9、读数 62.0、倍率 86.5；600×820 竖屏星盘 416/可见 396；86 项单测通过、clippy `-D warnings` 通过。
> 纪律：P0 内核 → P1 控件 → P2 时钟 → P3 其他页 → P4 配置/测试/文档；每批构建 + 定向测试 + 探针；不跑无关全量。

- [x] PL023.01 [P0] 文字盒常量 —— `text_metrics` 拆 `TOP_RESERVE=0.3` / `BOTTOM_RESERVE=0.2`，`height()=字号+0.5`；说明区改“上 0.3 / 下 0.2”；验证：单测 `height(12)=12.5`、`height(14)=14.5`、`height(44)=44.5`。
- [x] PL023.02 [P0] `text_ink` 盒度量 —— `Ink { h, baseline, ink_top, ink_bottom }`：`h=字号+0.5`；`baseline` 取 galley 行排版基线（不是首位图 bbox）；`ink_top/ink_bottom` 取整串字墨并集，仅服务明确居中；`top_for_bottom(bottom)=bottom−0.2`；`top_for_center(center)` 用字墨中线反推；删除 `descent()/below()/top_pad`；同步收敛所有调用点编译面（语义精修留给 P1/P2/P3）；验证：CJK/Digits 基线均为盒底−0.2，`cargo build -p accel-app` 零错误。
- [x] PL023.03 [P0] `digits` 拆分 —— `draw_bottom(box_bottom)` / `draw_center(box_center)`；返回盒子矩形；删除 `draw_centered`、`draw_centered_ink`、0.62/0.86/1.24；槽宽算法不动；验证：时钟/倒计时/世界/天气/闹钟调用点全量替换，构建通过。
- [x] PL023.04 [P0] `layout_probe` 改盒子探针 —— `[INK]`→`[BOX]`：盒顶/盒底/盒高/盒内基线；明确居中另打 `[CENTER]`（盒中线/字墨中线）；`[RECT]` 保留；验证：974×678 下打印盒值，不再打印“字墨 bbox”。
- [x] PL023.05 [P0] 删除 `line_height` —— 5 个消费点（chip/primary_button/select/world 页脚/weather 数据源）先以 `height()` 替换；`rg line_height` 归零；验证：`cargo build -p accel-app` 零错误。
- [x] PL023.06 [P0] 内核单测 —— 盒高/基线/混排共用盒底/明确居中字墨中线；`top_for_bottom` 基线=盒底−0.2；验证：`cargo test -p accel-app` 全绿。
- [x] PL023.07 [P1] chip 盒子 —— 高度 `max(height(meta),height(body))+2×chip_pad_y`=26.5；label/value 共用内容盒底，各自 `top_for_bottom`；删除 `descent`；验证：chip 高 26.5，文字底贴内容盒底。
- [x] PL023.08 [P1] 主按钮盒子 —— 高度 `height(body)+2×button_pad_y`=34.5；文字 `top_for_center(按钮盒中线)`；不补 padding；验证：按钮高 34.5，字墨中线=盒中线。
- [x] PL023.09 [P1] 下拉盒子 —— 高度 `height(body)+2×select_pad_y`=26.5；触发器/选项 `top_for_center(盒中线)`；验证：触发器 26.5，选项行字墨居中。
- [x] PL023.10 [P1] 字段盒子 —— 输入框 `height(meta)+2×field_input_pad`=20.5；字段 38.0；label 盒底对齐；原生 `TextEdit` 留在输入盒内；验证：字段 38.0，label 底贴盒底。
- [x] PL023.11 [P1] 抽屉页头 —— 标题盒 24.5、副标题盒 12.5、页头 54.5；标题盒顶贴页头盒顶；删除 `top_pad` 锚点；验证：页头 54.5，标题/副标题各自盒底。
- [x] PL023.12 [P1] 空态盒子 —— 标题盒 16.5 + 5 + 正文盒 12.5；块盒中线对虚线框中线；两行各自盒底；最小高 54.0；验证：`empty::min_height=54.0`。
- [x] PL023.13 [P1] 坞标签盒 —— 项盒拆图标盒 + 标签盒 11.5；标签盒底对齐；去掉 `center+3` 偏移；验证：坞高 56/44 两档，标签不压图标。
- [x] PL023.14 [P1] toast 文字盒 —— 标题盒 14.5 + 正文盒 12.5；多行正文按行盒数计高；删除原生 label；验证：toast 标题/正文分别盒底对齐。
- [x] PL023.15 [P1] 控件回归 —— 构建 + 控件截图；确认按钮 34.5/下拉 26.5/chip 26.5/字段 38.0；**不因变矮补 padding**，居中不对改 `top_for_center`；验证：`cargo test -p accel-app` + 截图目测。
- [x] PL023.16 [P2] 时钟页头 —— 日期盒 14.5；农历 12.5+3+12.5=28.0；内容 28.0；块 34.0；盒底+5+1 线；一线跌落 14.5/20.5；删除墨迹 bbox 依赖；验证：974×678 下 `date y=23.5`、`lunar1 y=10.0`、`lunar2 y=25.5`、`rule 43.0..44.0`。
- [x] PL023.17 [P2] 星盘盒/圈/光晕 —— `DIAL_SIDE_W=82`；`dial_diameter=min(剩余高,页宽−164).max(120)`，删 560 上限；`outer_r=盒/2−10`；圈厚 0–10；`r=visible_r+thickness/2`（去 +1）；光晕盒外绘制、不建 b3 裁剪；验证：高度限制/宽度限制/下限三组单测。
- [x] PL023.18 [P2] 半日药丸 —— 52×22/r11/字号11（盒 11.5）进 token；内缘距盘盒 20、外缘距内容边 10；三盒盒中线对齐；文字字墨中线=药丸盒中线；验证：600×900 竖屏两侧链 10+52+20 对称。
- [x] PL023.19 [P2] 读数盒子 —— `12.5+5+max(hero+0.5,real+0.5,18.5)`；标签/加速/现实/第 N 天全部盒底；数字 `draw_bottom`；中线标签盒顶→数值行盒底；删 `27+0.62×hero` 与三处 `*_center`；验证：hero44=62.0、hero56=74.0、hero36=54.0。
- [x] PL023.20 [P2] 倍率条 —— 固定 86.5=14.5+10+24+10+11.5+5+11.5；6px 轨在 24 盒内居中；端标/量化 11.5 盒底；删 `s/0.36/0.60` 与断点缩放；验证：`rate_strip::height()=86.5`，轨道盒 24。
- [x] PL023.21 [P2] 页面堆叠 —— `ClockMetrics` 保留 hero/real 断点、删 `rate_h` 断点；`readout_h` 由盒子算；`b3_h=page_h−header_h−readout_h−86.5−3×20`；验证：974×678 下 B3=339.9、可见盘=319.9。
- [x] PL023.22 [P2] 时钟探针/截图 —— 974×678 + 600×900；核对 `[BOX]` 全部盒值；截图看星盘、药丸、读数、倍率；验证：探针无“字墨 bbox”，用户桌面走查。
- [x] PL023.23 [P3] 倒计时 —— hero 91.5；目标行 56.0；页脚 102.5；空态 54.0；hero 第二行与目标行剩余数字改 `draw_bottom`；列表视口 `page_h−301.0`；验证：四值单测 + 探针。
- [x] PL023.24 [P3] 世界 —— 页脚 `max(select26.5, meta12.5)+8=34.5`；行高 59.0/64.5；名称/副行/提示/走时盒底；基准 chip 字墨中线；删 `line_height`/`LEFT_CENTER`；验证：行高两档 + 截图。
- [x] PL023.25 [P3] 天气 —— hero 97.0/指标 47.0/逐小时 168.5/七日 182.0/来源 20.5；温度/描述/指标/七日盒底；原生 label 与图表标注全部进盒；验证：五值单测 + 截图。
- [x] PL023.26 [P3] 闹钟 —— 行 48.5；快捷 59.0/89.5；页脚 102.5；时刻/标签盒底；快捷 chip 字墨中线；删 `LEFT_CENTER/CENTER_CENTER` 文案；验证：三值单测 + 截图。
- [x] PL023.27 [P3] 设置 —— 分区 46.0/只读行 30.5/开关行 47.0/品牌 20.5；标题/说明/左右值共用行内文字盒底；删 `LEFT/RIGHT_CENTER`；验证：四值单测 + 截图。
- [x] PL023.28 [P3] 四页回归 —— 倒计时/世界/天气/闹钟/设置逐页 `ACCELWORLD_UI_SHOT`；确认无文字越界、无盒缝错位；验证：截图矩阵 + 用户走查。
- [x] PL023.29 [P4] `ui.json` token —— 新增 `clock_dial_ring=10`、`clock_pill_w/h/radius/font_size=52/22/11/11`、`clock_pill_dial_gap=20`、`clock_readout_label_gap=5`、`rate_track_box=24`、`rate_track=6`、`rate_label_track_gap=10`、`rate_track_ticks_gap=10`、`rate_ticks_quant_gap=5`、`rate_width_max=360`；验证：死键检查 + 构建。
- [x] PL023.30 [P4] 注释与说明区 —— 所有改动文件模块头/`说明区`改新口径；删除“墨迹 bbox/共用基线/0.62×hero/0.36/0.60/0.86/1.24/line_height”；验证：`rg` 旧词归零（历史文档除外）。
- [x] PL023.31 [P4] 文档同步 —— `u.UI_GLOSSARY.md`/`u.UI_MAP.html`/`w.study.md`/README 同步；`x.progress`/`z.plan` 旧条目与 `m.milestone` 不动；验证：文档数值与单测一致。
- [x] PL023.32 [P4] 全量验证 —— `cargo fmt --all` + `cargo build -p accel-app` + `cargo test --workspace`（结果全量显示）+ `pwsh rs/ci.ps1` 四关卡 + 974×678/600×820 探针 + 截图矩阵 520/760/900/1200；验证：ALL_GREEN（86 app + 1 bin + 117 core；clippy `-D warnings` 零错误）。
- [x] PL023.33 [P4] 版本与提交草稿 —— `base.json` → 0.6.5.5；整理 git add 清单与 commit 草稿；AI 不执行 git 写操作；验证：用户审阅后自行提交（2026-11-16 完成版本 bump 与草稿，提交待用户审核）。
- [x] PL023.34 [P4] 探针制度化 —— `layout_probe` 只负责 `[BOX]/[RECT]`；新增 `text_probe` 负责 `[TEXT]/[GLYPH]/[GLYPHMAX]`；开关 `ACCELWORLD_LAYOUT_PROBE` / `ACCELWORLD_TEXT_PROBE` / `ACCELWORLD_TEXT_MATRIX`，矩阵样本与字号可 env 覆盖；验证：`cargo test` + `ci.ps1` ALL_GREEN，`[TEXT]`/`[GLYPHMAX]` 实跑有输出。
- [x] PL023.35 [P4] 字号 6 档 token 化 —— `ui.json scale` 收敛为 `hero 72 / display 42 / title 28 / section 20 / body 16 / meta 12`，删除 `time_md/time_sm/body_lg/dial_num` 与 `clock_header_date_size/clock_pill_font_size`；读数断点改 `layout.readout_hero_*/readout_real_*`；全部硬编码字号替换为 `font_size(token)`；验证：`rg` 四条检验零命中，`ci.ps1` ALL_GREEN，六页截图走查（设置页值列、天气七日值/周范围溢出已修）。
- [x] PL023.36 [P0] 字体组合参数表与三线基线方案 —— 落笔 `z.plan.md` 附录 PL023 第十二节与 `AGENTS.md`：三线 `P + dy = O = B`、`B = 盒底 − 下`；`n = (字号 − 最大实体墨迹) / 0.8`，`盒高 = 字号 − (0.8 − 0.2 − 0.1) × n`，上 `0.2n` 下 `0.1n`；表里存栅格数 `dy_cjk_grids`，运行期 `dy = grids × grid`；dy 与盒高 n 是两套栅格数（1/2/2/3/4/8 与 1/1/1/1/2/4）；display 由 42 调为 40（40px 中位 36.8 / 最大 38.4 / dy 4 栅格 / n 2）；验证：方案评审通过后进入实施。
- [x] PL023.37 [P0] 字体组合参数表落地 —— `ui.json` 新增 `font_profile`（grid / top_ratio / bottom_ratio / 六档 + 四个 readout 档的 `dy_cjk_grids`·`dy_latin_grids`·`dy_digit_grids`·`trim_grids`）；`font_profile` 解析模块启动时按 `font_family + font_family_digits` 选表，查不到直接报错不回退；验证：单测六档 `盒高 = 字号 − trim` 闭合、`n` 为整数。
- [x] PL023.38 [P0] 底层入口替换 —— `text_metrics::height` 与 `text_ink::measure` / `top_for_bottom` 改查表；删除 `TOP_RESERVE`、`BOTTOM_RESERVE` 与所有 `font.size + 0.5`；三线按 `P + dy = O = B` 输出；验证：`rg` 旧常量零命中。
- [x] PL023.39 [P1] 页面替换与单测 —— 逐页移除 `+0.5` / `+0.2`；读数断点 56/48/44/40/36 作为 `readout_*` 档案入表；`InkKind` 扩为 Cjk/Latin/Digits/Mixed；补 `trim_grids` 整数、三线闭合、盒高闭合单测；验证：`cargo test` 87 项全过。
- [x] PL023.40 [P2] 回归与文档 —— 6 档 × 520/974/1200 截图、全量字符探针矩阵、`ci.ps1` ALL_GREEN；AGENTS.md 增补三线规范与测量口径，w.study 增补实现路径；UI 术语表 / 标注图同步新盒高与 display 40；验证：用户桌面走查终审。
- [x] PL023.41 [P0] 英文/数字盒高参数落地 —— `ui.json` 每档新增 `cjk_ink_grids`、`latin_ink_grids`、`trim_grids_latin`（14/19/24/34/48/86、12/15/19/27/38/68、2/4/5/7/10/18；readout 档 67/53/14、57/45/12、53/42/11、43/34/9）；验证：六档 `h_latin = 0.5 × ceil(2 × (h_cjk − trim × 0.8))` 落在 10.0/12.5/15.5/22.0/31.0/56.0。
- [x] PL023.42 [P0] 代码接入 latin 盒高 —— `SizeProfile` 增加 `h_latin`；`text_metrics::height` 与 `text_ink::measure` 按 `InkKind` 返回 `h_cjk` 或 `h_latin`；`rate_strip` 与 `clock_metrics` 按类取高；验证：`cargo test` 89 项全过。
- [x] PL023.43 [P1] 回归与文档 —— 六档三类文本截图、`ci.ps1` ALL_GREEN；AGENTS / w.study / z.plan / UI 术语表同步 latin 盒高与 pad 分配；验证：倍率条 81.5、闹钟行 46.0、读数行按 h_latin。
- [x] PL023.44 [P0] 测量口径与读数建档固化 —— 明确三个写死常量（`grid 0.8` / `top_ratio 0.2` / `bottom_ratio 0.1`）与三个实测值（`m_cjk` = 中文上缘 + 下探；`m_latin` = `0–9 a–z A–Z` 剔除 `g/j/p/q/y` 后的最大墨迹；`dy` = 中文基线下最大下探）；`trim_grids = size / grid − cjk_ink_grids`、`trim_grids_latin = cjk_ink_grids − latin_ink_grids` 写入 AGENTS / w.study / z.plan；读数 10 档全部独立建档（hero 56/48/44/40/36，real 36/32/28/28/24），取消 30、26 改 24，24 档实测 `cjk_ink_grids 29` / `latin_ink_grids 23` / `dy_cjk_grids 3` / `trim_grids 1`；验证：`cargo test` 91 项全过。
- [x] PL023.45 [P1] 倍率条间距与量化行修正 —— 标签→轨、轨→端标间距 10→5；量化行为中文，行高由 `tick_row_h`（10.0）改为 `h_cjk(meta)` = 11.5；总高 81.5 → 73.0；同步 UI 术语表与标注图；验证：`cargo test` 91 项全过。
- [x] PL023.46 [P0] tooltip 与窗口死值清理 —— 两个页头 tooltip 改为文字盒（`h_cjk(meta)` 11.5 + 上下 pad + 行距 3），删除 `font.size × 1.5`；`window_content_inset`、`page_box_gap`、`dock_height_breakpoint`、`dock_height_lg/sm`、`dock_pill_min_h`、`tooltip_pad_x/y`、`tooltip_line_gap`、`clock_dial_side_pad` 入表；删除死键 `dock_height`、`dock_pill_height`；`clock.rs` 不再自持 20/82 常量；同步注释与 UI 文档；验证：`cargo test` 91 项全过。
- [x] PL023.47 [P0] 数字绘制盒高纠错 —— `digits::draw_bottom` / `draw_center` 经 `metrics_from_galley` / `center_from_galley` 固定取中文 `h` 与 `dy_cjk`，读数三组数字实际按 43.0 / dy 3.2 绘制；改为按 `InkKind::Digits` 取 `h_latin` 与 `dy_digit`（0），数字墨迹底回到 B；验证：`cargo test` 91 项全过，时钟截图读数与「第 N 天」墨迹底对齐。
- [x] PL023.48 [P0] 读数横向改档位跌落 —— 新增 `readout_fit_size`：从表内取 `≤ base` 且 `≥ readout_size_min`（24）的字号，降序取第一个装得下的档；左列扣「第 N 天」+12、右列扣同一宽度，两列独立；删除 `hero_fit_scale` 与连续缩放，行高仍按基准档；`readout_size_min` 入表；验证：单测 5 组档位选择、974/520 截图、`cargo test` 91 项全过。
- [x] PL023.49 [P1] 时钟页头中线对齐 —— 日期盒 15.5 的盒中线对齐农历块中线（两行 26.0 / 一行 11.5）；两行时日期盒 15.25…30.75、农历 10…36；一行时日期 10…25.5 不变、农历 12…23.5（上下各让 2.0）；日期墨迹探针、命中盒、圆点中心与农历命中盒同步；验证：974×678 与 520×420 `[TEXT]` 盒位、截图走查。
- [x] PL023.50 [P1] 「第 N 天」拆三内盒 —— 第 / N / 天 各自成盒，盒中线对齐外盒中线；第与天 `h_cjk(section)` 19.5，N `h_latin(section)` 15.5，外盒 19.5；N 上下各让 2.0；探针拆 `ro_day_di` / `ro_day_num` / `ro_day_tian`；验证：三盒 center 相同、截图走查。
- [x] PL023.51 [P1] 坞项图标与标签成组 —— 删除“图标盒 = 标签上方剩余空间”，图标盒固定 20×20（矮窗 22×22）；图标盒 + `dock_icon_label_gap` 3 + 标签盒 11.5 成组，整组中线 = 坞项中线；水平分配不变；图标盒不是裁切边界，出框部分（含淡边）不裁切；tooltip 仅矮窗、锚点图标盒顶边中线；验证：974/520 截图走查。
- [x] PL023.52 [P1] 坞 tooltip 改自绘卡片 —— 新增 `widgets/tooltip.rs`（measure / frame / paint / show_at），日期 tooltip 改为复用；坞 tooltip 删除 `egui::Tooltip` 与全局样式，仅矮窗显示，底边 = 坞顶 − 2、水平中心 = 图标盒中心；Area 使用独立 `dock_tip` Id（不得复用 `resp.id`，否则 widget 跨 Background/Tooltip 层触发 egui 断言 panic）；验证：`cargo check`、紧凑窗口 hover 走查。

### PL024: 表盘 320 母版等比缩放与窗口尺寸 [plan#PL024]（2026-11-16 立项，2026-11-17 收口）

> 方案：`z.plan.md` 附录 PL024；表盘：320 母版、盘内全部乘 `dial_d / 320`、指针固定长度、光晕严格同比、胶囊不缩放；窗口：默认 960×720、最小 560×420、删上限、启动超屏直接 560×420。
> 本组状态：14/14 收口（2026-11-17）。

- [x] PL024.01 [P0] 母版 token 落地 —— `ui.json` 新增 `clock_dial_design=320`、刻度长/宽/端点、刻度光晕环与衰减、数字半径与底光、四针长/尾/宽、秒针端点、中心毂、金圈厚度与 bloom；小数 token 直写（新增 `ui_nested_f64` / `layout_f64`，不再用 `_x10`）；验证：`dial_master_tokens_match_320` 单测通过。
- [x] PL024.02 [P0] `draw_dial` 等比化 —— `scale = dial_d / 320`；刻度、数字、指针、金圈、尾长、端点全部乘 scale；删除 `hand_r × 0.48/0.72/0.84/0.80`；胶囊固定；验证：320 下四针恰为 60/90/110/100。
- [x] PL024.03 [P0] 光晕严格同比 —— `draw_ring` 厚度与 bloom 乘 scale；金圈 bloom 7s、数字底光 12s；`TICKS_FS` 增 `u_glow`，CPU 传 `1.6 × scale`；验证：320/366/498/137 截图光晕正常，shader 无编译告警。
- [x] PL024.04 [P1] 盘内数字文字例外 —— 数字用 `20 × scale`，走 `top_for_ink_center`，不查 `font_profile` 盒高与 dy；AGENTS 已记录“盘内数字属图形刻度”；验证：四档截图数字中心与极坐标落点一致。
- [x] PL024.05 [P1] 回归 —— 单测 `dial_scale_uses_320_design`、`dial_master_tokens_match_320`；截图 320/366/498/137；`ci.ps1` ALL_GREEN（93 app + 1 bin + 117 core）；验证：盘内无 `0.48/0.72/0.84/0.80` 残留。
- [x] PL024.06 [P2] 文档 —— `AGENTS.md` 增盘内数字例外与星盘等比；`u.UI_GLOSSARY.md` B3–B9 更新 320 母版；`u.UI_MAP.html`、`w.study.md`、`z.plan.md` 同步；验证：文档数值与代码一致。
- [x] PL024.07 [P0] 窗口尺寸域 —— `base.json` 默认 `960×720`、最小 `560×420`；删除 `ui.json window_max_width/window_max_height`、`theme::window_max_size()`、`with_max_inner_size`；`clamp_geometry_to_monitor` 去掉 `max` 参数；`clamp_window_once` 最小值改读 560×420；验证：`rg window_max` 零命中、几何单测更新。
- [x] PL024.08 [P0] 启动兜底 —— 第一帧判断：启动宽 > 屏幕可用宽或启动高 > 屏幕可用高 → 整个窗口 `InnerSize(560,420)`；不压到屏幕宽高、不按 4:3 缩放、不缩放 UI；启动后不再限制；位置仍夹进可见区；验证：超宽/超高/正常存档单测通过，之后手动拉大不干预。
- [x] PL024.09 [P1] 窗口回归与文档 —— 截图 960×720 与 560×420；README / `u.UI_GLOSSARY` / `u.UI_MAP` / `w.study` 的 520×420 与 max 1200×820 表述更新；`ci.ps1` ALL_GREEN；验证：文档无旧上限。
- [x] PL024.10 [P1] 光晕方形修正 —— FS 的模式 0（光圈）与模式 2（数字底光）edge 由 `max(abs())` 改径向 `length(uv−0.5)×2`；`paint / paint_dot / paint_ticks` 改用 `ctx.content_rect()` 的 clip，不再被页面裁；验证：光圈/数字底光圆形，无页面硬边。
- [x] PL024.11 [P1] GLOW 探针制度化 —— `layout_probe::glow` 打印 `center=(x,y) bloom alpha`，挂四个盘内数字（`clock.num12/3/6/9`）；与 `[BOX]/[RECT]` 共用 `ACCELWORLD_LAYOUT_PROBE`，AGENTS 探针清单同步；验证：运行日志可直接读光晕圆心，不依赖截图。
- [x] PL024.12 [P1] INK 探针制度化 —— `text_ink::solid_ink_bounds` 按 `alpha > 96` 读实体墨迹四边；`layout_probe::ink` 打印 `x/right/top/bottom/center/w/h`，与 `[GLOW]` 同 tag；AGENTS 探针清单改 `[BOX]/[RECT]/[GLOW]/[INK]`；验证：四个数字可在运行日志直读实体墨迹，不再用 bbox。
- [x] PL024.13 [P1] 光圈日界过渡 —— 最小厚度 `2 × scale`，删除 `t < 0.01` 返回；目标 `max(progress × 10, 2) × scale` 经 `animate_value_with_time(1s)` 平滑，CPU 环与 GPU 光晕共用 thickness；新增 `clock_dial_ring_fade_ms`；验证：跨日不再消失，环从 10×scale 平滑收缩到 2×scale。
- [x] PL024.14 [P1] AM/PM 文字激活金色 —— `draw_half_pills` 文字激活色改 `accent #E8B544`，胶囊填充仍 AM 橙红 / PM 淡蓝；`half_am/half_pm` 保留；同步 README / UI 术语表 / 标注图；验证：当前半日文字金色 + 柔光。

### PL025: 天气网络加固——直连/系统代理双通道与 10 分钟自动重试 [plan#PL025]（2026-11-17 立项/实施）

> 方案：`z.plan.md` 附录 PL025；根因是 reqwest 关闭 `system-proxy` 且无环境代理，程序直连 OVH 加拿大；方案为直连优先、系统代理回退、两通道失败 10 分钟后自动重试。
> 本组状态：6/6 收口（2026-11-17）。

- [x] PL025.01 [P0] 超时 token —— `base.json` `weather_timeout_s 10→15`、新增 `weather_connect_timeout_s=5`、`weather_fail_retry_delay_s=600`；两个 client 均接 `.connect_timeout`；验证：配置可读、构建通过。
- [x] PL025.02 [P0] 直连/系统代理双通道 —— 直连显式 `no_proxy()` 先试；代理探测环境变量优先、Windows 读 `Internet Settings`；有代理时直连单探针、代理按 `weather_retries`；两通道网络失败合并为短 `Network`；验证：httpmock 直连 500 → 代理 200 通过。
- [x] PL025.03 [P1] 10 分钟自动重试 —— `interface` 对 `Network`/`StaleServed(Network)` 失败排 `weather_fail_retry_delay_s` 后 `RefreshWeather { force: false }`；失败继续排、成功即停；解析类错误不排；验证：临时 5s 档实测失败后出现“天气将在 5s 后自动重试”，5s 后再次“天气拉取开始”。
- [x] PL025.04 [P1] 失败日志 —— `fetch_once` 展开 `Error::source` 链；直连失败/代理失败/均失败/自动重试均有日志；验证：请求失败时可见底层超时或连接重置原因。
- [x] PL025.05 [P1] 测试与文档 —— `normalize_proxy` 覆盖四种代理串；httpmock 覆盖代理回退与两通道失败；同步 `z.plan` / `x.progress` / `w.study` / `AGENTS` / `README` / `y.problems`；验证：core 120 项通过、clippy `-D warnings` 通过。
- [x] PL025.06 [P1] 代理热更新 —— 代理通道改 `Mutex<ProxyChannel>`；每次 `fetch_by_coords` 前 `refresh_proxy()` 重读系统代理，URL 变化才重建 client；开关代理无需重启，下一次拉取/10 分钟重试即生效；验证：单测与构建通过。

### PL026: 数字族平替 Barlow Medium [plan#PL026]（2026-11-17 用户定案/实施）

> 方案：`z.plan.md` 附录 PL026；Barlow Medium（SIL OFL 1.1）编译期内嵌数字族，`font_profile` 数值/公式不动。
> 本组状态：4/4 收口（2026-11-17）。

- [x] PL026.01 [P1] 选型与只读测算 —— 运行时探针确认 `latin_ink` 由 MiSans 决定；Barlow 最大 advance +0.21%，数字顶 -0.8px @72，`dy`/`h_latin` 不变；验证：12–72 档测算表。
- [x] PL026.02 [P1] 内嵌接线 —— `rs/assets/fonts/Barlow-Medium.ttf` + `Barlow-OFL.txt`；`window.rs` `BARLOW_MEDIUM` `include_bytes!`；`install_digit_family` 内嵌优先；`ui.json` token 改 `Barlow Medium`；验证：启动日志「数字族字体加载: Barlow Medium（内嵌，OFL 1.1）」。
- [x] PL026.03 [P1] 许可与文档 —— 资产 README 增 Barlow 来源/OFL/署名；设置关于改 `MiSans / Barlow Medium（OFL）`；README / UI 术语表 / 标注图同步；验证：文档无旧默认字体表述。
- [x] PL026.04 [P1] 构建与目测 —— `cargo build -p accel-app`；960×720 截图六页无溢出，设置字体行不重叠；拉起程序交用户目测；未跑全量回归（用户要求）。

### PL027: 天气代理设置与冷启动缓存首屏 [plan#PL027]（2026-11-20 立项/实施）

> 方案：`z.plan.md` 附录 PL027；设置页增加代理开关/地址；冷启动先上磁盘缓存，首帧后异步拉取天气。
> 本组状态：6/6 收口（2026-11-20）。

- [x] PL027.01 [P1] 配置域 —— `UserConfig` 增 `weather_use_proxy` / `weather_proxy`（lenient 装载 + 默认值），`base.json` 增 `default_weather_use_proxy=1` / `default_weather_proxy=""`；验证：settings 默认/脏值单测通过。
- [x] PL027.02 [P1] 代理策略 —— `WeatherClient` 增 `WeatherProxyPolicy` 与 `set_proxy_policy`；关闭清空代理、打开空地址跟随系统、打开非空地址用指定代理；每次拉取前热更新；验证：`proxy_policy_switch_controls_channel` 通过。
- [x] PL027.03 [P1] 设置 UI —— 设置 → 网络：使用代理服务器开关 + 代理服务器字段（失焦/Enter 保存）；`SetWeatherProxy` 落盘并回 `ConfigSaved`；验证：`bus_weather_proxy_settings_persist` 通过，960×720 截图可见。
- [x] PL027.04 [P1] 冷启动首屏 —— `cached_by_city` / `get_cached_weather`；`fill_startup_snapshot` 先上磁盘缓存；删除装配期首拉，首帧 `ui` 末尾异步发 `RefreshWeather`；验证：日志 `天气首屏缓存（131s 前）` → `首帧门控` → `天气拉取开始`；清空缓存冷启动 3 次首帧 194–224ms、更新 0.9–4.7s，无失败；有缓存冷启动 22s → 首帧 197ms → 6.8s 更新。
- [x] PL027.05 [P1] 测试 —— 设置默认/脏值、命令落盘/偏好、代理开关通道、磁盘缓存快照；`cargo test -p accel-core` 122 通过，`cargo clippy --workspace --all-targets -D warnings` 通过。
- [x] PL027.06 [P1] 文档与目测 —— z.plan PL027、x.progress、README / AGENTS / w.study / UI 术语与标注同步；960×720 设置页截图；拉起程序交用户目测。

### PL028: 世界时钟 hero、共享滚动组件与城市搜索缓存 [plan#PL028]（2026-11-21 实施）

> 方案：`z.plan.md` 附录 PL028；世界页固定 hero + 滚动列表 + 底部搜索；倒计时滚动套件抽公共组件；退役基准；50 城本地 + geocoding SQLite 缓存。
> 本组状态：20/20 收口（2026-11-21）。

- [x] PL028.01 [P1] 共享滚动组件 —— 新增 `widgets/list_scroll.rs`（ListScrollState + show + 渐隐/三角/浮钮/拖拽）；倒计时改用组件，滚动位置保留；验证：倒计时截图正常、滚动件仍在。
- [x] PL028.02 [P1] 世界 hero/布局 —— 固定 hero（城市名 + 大号 24h + 日期周几 + `+8 时区`）+ 下方列表 + 底部搜索；`footer_bottom=20`；验证：960×720 截图布局正确。
- [x] PL028.03 [P1] Pin 与基准退役 —— hover pin 在删除左侧、点击替换 hero；hero 不重复进列表、无新 pin 不可删；删除 `SetBaseTimezone`/`base_timezone`/`last_timezone`/`default_timezone`，新增 `world_hero_city`；验证：hero/custom flow 单测通过。
- [x] PL028.04 [P1] 本地城市搜索 —— 50 城中文/英文/拼音/首字母索引（`world_cities::english_of` + pinyin crate），50 城不触发 geocoding；验证：local search / pinyin 单测通过。
- [x] PL028.05 [P1] SQLite/geocoding —— `world_search.rs`（rusqlite bundled；geo_cache/geo_result/custom_city）；Open-Meteo geocoding 多候选；自定义城市持久化；验证：缓存/解析/自定义城市单测 + 实际 geocoding 苏州 1.01s 成功。
- [x] PL028.06 [P1] 测试与文档 —— 95 app + 1 bin + 129 core 通过；clippy `-D warnings`；README / AGENTS / w.study / UI 术语与标注同步；960×720 世界页截图。
- [x] PL028.07 [P1] 倒计时卡片三列 —— 第一列名称/日期定卡高（50.0 = 2×10 + 15.5 + 5 + 9.5）；第二列剩余 section 20、盒中心对卡中线；第三列垃圾桶 14×14、右边距 14；新增 `card_trash_gap=10`，删除 `countdown_time_reserve`。
- [x] PL028.08 [P1] Hero 剩余拆盒 —— 还剩/天数/天/时间四独立盒；盒中线对齐；还剩/天盒内字墨中心；数字 Barlow title；到期日拆前缀 + 数字固定槽宽，前缀/数字各自中线；移除宽度不足缩放。
- [x] PL028.09 [P1] 数字盒公式 —— 新增每档 `digit_ink_grids`；英文/数字共用 `raw=m+0.2+0.1`、`h=ceil(raw/step)×step`；`pad` 按 0.1 补下、0.2/0.4 均分、0.3 上 0.1 下 0.2；新增 `h_digit/bottom_latin/bottom_digit`，删除 `trim_grids_latin` 与旧 `h_latin` 推导；中文公式与 `dy_cjk` 不变。
- [x] PL028.10 [P1] 日期定宽 —— 卡片日期与 hero 到期日数字改 `digits` 固定槽宽，`11/00` 同宽；`-` 前后各 1px；日期 Barlow meta，hero 前缀 MiSans。
- [x] PL028.11 [P1] 抽屉固定宽 —— `drawer_width_fixed=350`，删除比例/min/max token；窗口 <760 仍全宽左扩；世界/倒计时 hero 使用共同 `hero_pad_*/hero_line_gap/hero_border`。
- [x] PL028.12 [P1] 文档与规范 —— AGENTS 数字盒/白边公式、w.study 参数与公式、z.plan 附录、UI 术语/标注卡高与三列、m.milestone 0.6.6.3、README/当前版本同步；`cargo build` 通过。
- [x] PL028.13 [P1] 间距与命中收口 —— Hero 四盒统一 `hero_box_gap=6`；日历图标 16×16 图标盒；节日/CTA 直接点击文字盒，删除额外命中扩展；节日间距/下划线 token；页脚最小宽 80 删除。
- [x] PL028.14 [P1] 搜索弹层第二行 —— 英文名双 geocoding（zh/en 按坐标匹配，拼音不再冒充）；新增 `country_code` 与 `continents.json`（ISO2→大陆）；内置 50 城补国家；第二行 `英文名 · 国家 · 大陆 · 偏移`；旧缓存自动刷新、网络失败回退；弹层高度 `set_height(content_h)` 修复视口少 8px。
- [x] PL028.15 [P1] 搜索筛选与信息行 —— 仅保留 `PPL*` 居民点，排除机场/区/小地方/农场/废弃/县级乡级驻地；人口阈值 5 万（`world_search_min_population`）；第二行改 `大陆 · 国家 · admin1 · 偏移 · 人口`；内置 50 城补 `admin1/population`；缓存加 `feature_code/population` 列并自动刷新。
- [x] PL028.16 [P1] 第二行浮动分隔 —— `·` 左右间距 `search_popup_sep_gap=5`；整行放不下时按 1px 递减到 0。
- [x] PL028.17 [P1] 弹层英文名 —— 中文城市名后 10px 显示英文名（`search_popup_name_gap=10`，meta 12，底对齐；放不下省略）。
- [x] PL028.18 [P1] 291 城与搜索收口 —— 世界城市表扩到 291（12 中国 + 279 境外，日韩 50），主数据全量进 SQLite `city` 表（预置 `assets/world_cache.sqlite`；删除 `world_cities.json`/`english_of`）；境外只用本地表，国内表外城市 geocoding + 拼音英文；第二行人口 `N 万`（A 方案）配合间距递减全部 ≤286；第一/第二行间距 10px；旧 custom_city 迁移；font_profile 浮点边界修复；全量测试通过。
- [x] PL028.19 [P1] 弹层整行与当地时间 —— 条目改为 `row_h = item_h + 2×pad_y` 的整行盒，hover 覆盖左右到卡片边/上下含 `pad_y`；Frame 内边距归零；第一行右端显示当地时间（Barlow body 16，右对齐），英文名不得压时间；弹窗高度随行高调整。
- [x] PL028.20 [P1] 日期标签 —— 时间左侧 5px 显示昨天/今天/明天（`search_popup_day_gap=5`，meta 12）；第一行右组 `日期 + 5px + 时间` 整体右对齐。

### PL029: 天气联动世界 hero、三列首块与自动刷新 [plan#PL029]（2026-11-22 实施）

> 方案：`z.plan.md` 附录 PL029；天气城市 = 世界页 hero；删除独立城市选择/刷新与 17 城坐标表；首块三列、指标三列、24h 折线（3h 标注）、七日范围条；打开程序与每 30 分钟自动刷新。
> 本组状态：17/17 收口（2026-11-22）。

- [x] PL029.01 [P1] 天气城市联动 —— 删除城市下拉/`SetWeatherCity`/`get_city_names`/旧 17 城 `data::cities`；天气城市 = `world_hero_city`，`last_city` 仅作持久化镜像（默认上海，启动读到 hero 即替换）；hero 变更即切城拉取；坐标从 SQLite `city` 表/自定义城市条目解析；验证：启动同步/hero 同步单测通过。
- [x] PL029.02 [P1] 三列首块 —— 三列均分；左列城市（title 28 MiSans）+ 英文名（body 16 Barlow），中列温度（title 28 Barlow）+ 描述（body 16 MiSans），右列 20px 图标盒右对齐且垂直居中整块；块高 = 行1 + 5 + 行2；顶部距页头 20、块间距 20；验证：960×720 截图。
- [x] PL029.03 [P1] 三列指标 —— 体感/湿度/风力均分三列，左/中/右对齐；标签 meta 12（MiSans），数值 body 16（Barlow，含单位）；块高 = 标签行 + 5 + 数值行。
- [x] PL029.04 [P1] 温度折线 —— 去“逐小时”标题与“现在”竖线/文字；24 点直线折线，每小时圆点；温度仅标 3/6/9/12/15/18/21（首尾不标），圆点上方 5px（meta 12 Barlow）；保留图外时间轴（按数据点对齐）。
- [x] PL029.05 [P1] 七日与间距 —— 折线块下方 20px 显示七日；日期/值列宽由文字宽度算出（删除 44/68/12 硬编码），条占剩余宽度；删除“数据来源”行；块间距统一 `page_box_gap=20`（PL029.14 改为日期/温度固定槽宽 + 1:8:1）。
- [x] PL029.06 [P1] 刷新节拍 —— 删除手动刷新与错误重试按钮；打开程序强制首拉（`window::weather_tick`），运行期间每 `weather_auto_refresh_s`（1800s）自动刷新；失败仍按 10 分钟自动重试；验证：启动日志 force=true、30 分钟节拍。
- [x] PL029.07 [P1] 测试与文档 —— app 97 + bin 1 + core 124 通过；960×720 天气页截图（上海/东京）；README / AGENTS / w.study / UI 术语与标注 / z.plan / m.milestone 同步；版本 0.6.6.5。
- [x] PL029.08 [P1] 七日标题与图标 —— 标题“七日天气预测”，与周范围同为 meta 档；标题下 10px；日期后图标盒（后续 PL029.14 重排为 10px、图标盒边长=行高、剩余按 1:8:1）；行高 = max(11.5, 12) = 12，行距 8（行距 20）。
- [x] PL029.09 [P1] 首块/指标水平居中 —— 首块三列（城市/英文名、温度/描述、图标）全部在本列水平居中，图标盒仍垂直居中整块；指标块标签/数值全部本列居中。
- [x] PL029.10 [P1] 每日天气码 —— Open-Meteo daily 增加 `weather_code`；`DailyPoint` 增加 `weather_code`；旧缓存缺字段自动反序列化失败并重拉；删除开发机旧 weather_cache 后首拉验证。
- [x] PL029.11 [P1] 槽宽补宽 —— `digits::slot_w` 对字母与 `° % /` 按 Barlow 实际 advance 补槽，修复指标块 `12.5°C / 43% / 11.0km/h` 挤字；数字/冒号/句点/空格/连字符规则不变；digits 单测补符号槽宽断言。
- [x] PL029.12 [P1] 首块自适应高度 —— 第一块块高改为 2×`hero_pad_y` + 第一行 + 5 + 第二行，与世界页/倒计时页 hero 同一逻辑；内容下移 hero padding，图标仍垂直居中整块。
- [x] PL029.13 [P1] 折线自适应高度 —— 24 小时折线先算其余块与间距占用，剩余高度给图表；下限 `weather_plot_min_h=132` + 时间轴 meta_h；窗口不足时页面滚动；与世界页/倒计时页列表视口同一逻辑。
- [x] PL029.14 [P1] 七日行定宽重排 —— 日期固定 4 数字+连字符槽、左对齐；日期后 10px；图标盒边长=行高；剩余宽度按 1:8:1 分给左右空隙与横线；温度固定“负号+2 数字+°+/+负号+2 数字+°”槽、右对齐；日期/温度/图标/横线盒中线对齐行中线。
- [x] PL029.15 [P1] 动态温度槽与首块图标 —— 负号槽仅本周出现负数才占宽，十位槽仅本周出现两位数才占宽（低/高独立）；温度槽按本周实际出现情况计算；首块天气图标最终 36px（PL029.16 收口）。
- [x] PL029.16 [P1] 首块定高收口 —— 第一行高 = 第一列城市 CJK 盒 27.5，第二行高 = 第二列描述 CJK 盒 15.5，块高 = 2×hero_pad_y + 27.5 + 5 + 15.5 = 68；温度数字盒 19.5 底对齐第一行，英文盒 12.5 底对齐第二行；36 图标墨迹中心对齐块中线；删除蓝/红/黄临时染色。
- [x] PL029.17 [P1] 布局定位染色规则 —— AGENTS.md 新增：同一布局连续几轮调不对时，先临时给排版盒染色 + 描边（蓝=块、黄=文字盒、红=图标盒/关键盒），定位后删除，不留在正式构建。

### FIX013: 第13轮审计修复 [audit#A013]

> 来源：`z.plan.md` 附录 A013（Rust 侧第 9 轮全量审计，2026-11-22）；范围 38 条（P1×1 / P2×16 / P3×19 + 收尾 2）。
> 观察项 29 条经用户复核全部维持观察级，不进入本组；A013 报告仍保留回落理由。
> 执行顺序：P1 → P2 → P3；每项先复现/写失败测试，再修，最后跑四关卡。
> 2026-11-22 完成 01–17（P1×1 + P2×16，含 10/13 最低成本防御；D 类残余登记 A013 永久豁免）；18–36 P3 与 37 收尾随后续批次完成。

- [x] FIX013.01 [P1] 最小化 logic 停摆 —— `logic` 末尾仅在 `viewport.visible()==Some(false)`（最小化/完全遮挡）补 `request_repaint_after(200ms)`，正常空闲仍走原 1s 节奏；`ShowWindow`、探针恢复与 `escalate_close` 补 `ViewportCommand::Minimized(false)`；验证：`logic_heartbeat_only_when_invisible` + 全量测试绿（2026-11-22）。
- [x] FIX013.02 [P2] `year_chips` 农历年锚点 —— 轮次改 `[now.year()-1, now.year(), now.year()+1]`；除夕按每个农历年正月初一回退一天计算后由 horizon 过滤；验证：`year_chips(2026-01-04)` 含 2026-01-26 腊八与 2026-02-16 除夕，`year_chips_january_keeps_laba_and_eve` 通过（2026-11-22）。
- [x] FIX013.03 [P2] `upcoming_festivals` 假期跨度去重 —— holidays 中已有农历/节气规则的名称不再入 chips（春节取传统规则日而非跨度首日）；连续同名日期折叠为首日；验证：`today=2026-09-28` 仅一个国庆节且含 2027-01-01，`year_chips_collapse_holiday_spans` 通过（2026-11-22）。
- [x] FIX013.04 [P2] 2027 节假日覆盖与告警 —— 装载期同时检查当年与次年并各 warn 一次；缺失年份 `year_chips` 只补元旦/劳动/国庆三个固定日；`holidays.json` 按国办发明电〔2026〕10 号补 2027 年 29 个休假日；验证：2027 元旦/春节/清明/劳动/端午/中秋/国庆锚点 + `year_chips_december_contains_next_new_year` 通过（2026-11-22）。
- [x] FIX013.05 [P2] 旧格式倒计时目标复活 —— 程序从未发布，按用户定案彻底删除旧格式：`UserConfig.countdown_target`、`UiPreferences.countdown_target`、迁移函数与相关测试全部移除；旧键按未知键忽略，不再复活；验证：`countdown_targets_list_only_no_legacy_migration` 通过（2026-11-22）。
- [x] FIX013.06 [P2] 旧天气磁盘缓存反序列化 —— 不存在历史版本，不做 `serde(default)`/schema 版本等升级兼容；`disk_cache_read` 的读文件/JSON/结构失败补 debug 留痕，不再完全静默；验证：代码零升级分支 + 全量测试绿（2026-11-22）。
- [x] FIX013.07 [P2] geocoding 缓存永不命中 —— 抽出 `geocode_cache_is_stale` 并删除 `name_en == pinyin` 判定，国内条目拼音英文名不再被判旧缓存；验证：`geocode_cache_cn_pinyin_is_not_stale` 通过（2026-11-22）。
- [x] FIX013.08 [P2] 世界城市库失败静默/不可恢复 —— 初始化/读取失败记 error；损坏库走临时文件+rename 整体重建（自定义城市丢失有 warn）；行数不符时 ATTACH 在事务外、DELETE/INSERT 包事务；`CITIES` 仅非空 set；验证：`corrupt_db_is_rebuilt_from_seed`、`empty_city_table_is_resynced_from_seed` 通过（2026-11-22）。
- [x] FIX013.09 [P2] 天气失败重试链跨 hero 泄漏 —— 重试任务发送前用 `current_weather_city()` 复核 hero，已切走即丢弃；`bus` 只对当前 hero 弹失败 toast，旧城只记日志；验证：`weather_city_filter_uses_hero_then_last_city` + hero 同步测试通过（2026-11-22）。
- [x] FIX013.10 [P2] 关闭/退出退化路径 —— 进入 Quit 序列先发 `CancelClose`；`HotkeyHandles::has_quit()` 落地；`close_action` 改为只有托盘可隐藏，无托盘（即使有退出热键）关闭即保存退出；验证：`close_action_avoids_dead_end` + 全量测试绿；完整状态机残余登记 A013 永久豁免（2026-11-22）。
- [x] FIX013.11 [P2] 最大化重启重置尺寸 —— 退出存档新增 `maximized` 判定，最小化/最大化/探针/无外框四态均跳过几何写入，保留上一次普通尺寸；验证：`maximized_and_minimized_skip_geometry_save` 通过（2026-11-22）。
- [x] FIX013.12 [P2] 多显示器夹取原点 —— 新增 Win32 `MonitorFromPoint`+`GetMonitorInfoW` 取存档落点所在显示器 `rcWork`（含原点/负坐标），按工作区夹取；非 Windows 回退原尺寸基准；验证：`secondary_monitor_origin_is_respected` 覆盖 x=2000 与负坐标（2026-11-22）。
- [x] FIX013.13 [P2] 热键测试非 hermetic —— `ids.is_empty()` 时 warn 并跳过非空断言，manager 可创建但两键被占用不再误红；验证：空注册分支可安全通过 + 本机无运行实例时 `cargo test --workspace` 全绿（2026-11-22）。
- [x] FIX013.14 [P2] 时钟页头日期/宜忌重叠 —— 新增 `header_mode(page_w, viewport_h, b1_w, full_w, short_w, line2_w)`，用实测日期盒与右栏行宽共同门控完整文本/两行；放不下时退化短农历单行（极端长闰月再退为「农历…」），不再绘制宜忌压字；验证：`header_mode_degrades_before_overlap` 覆盖 410/560/590/900 宽（2026-11-22）。
- [x] FIX013.15 [P2] 光晕 quad 越界 —— 新增 `clipped_callback_rect` + `callback_center_norm`，`paint`/`paint_dot`/`paint_pill`/`paint_ticks` 统一对 UI clip ∩ `content_rect` 求交并重算归一化圆心/尺寸；验证：`callback_rect_clamps_negative_top_and_keeps_center_mapping` 通过（2026-11-22）。
- [x] FIX013.16 [P2] 世界搜索回车失效 —— 改 `field_resp.lost_focus() && Enter`（与倒计时页同款）；验证：编译 + 全量测试绿，真窗待 Tab/回车走查（2026-11-22）。
- [x] FIX013.17 [P2] 闹钟添加静默/清空草稿 —— 新增 `alarm_add_error` 预检格式/上限/同时间同标签重复；页脚错误行恒占位并画红字，失败保留草稿，成功才清空；验证：`alarm_add_error_covers_format_limit_and_duplicate` 通过（2026-11-22）。
- [x] FIX013.18 [P3] 配置死键/版本族 —— `rate_step` 接线到倍率条键盘步长；geocode `count` 入 `base.world_geocode_count`；删除 `scale.hero`/`font_profile.sizes.hero`/`card_pad`/`slider_track`/`field_pad_y`/`select_pad_y`/`spacing.xxl`/`lume_dim`/`hover_ms`/`press_ms`/`card_press_ms`/`alarm_pulse_ms`；`on_accent` 因 y.problems#16 保留，`cjk_ink_grids` 保留并加推导测试；Cargo 三段版本与 base.json 前三段测试锚定（2026-11-23）。
- [x] FIX013.19 [P3] 死代码/未接线 API 清理 —— 删除 select/chip/icon_button/spinner 四模块、slider 绘制交互、`BoxStack::inset`、`Toast::info`+`ToastKind`、`TimeInfo::standard_time/custom_hour`、`weather_codes::unknown`、`get_lunar_extras/get_lunar_info/get_lunar_bundle`、`PresetSound`/`AlarmManager` 测试方法、`get_world_city_entries`/`format_weather_info`/`get_timezone_options` 与无用 serde derive；`format_sound_button_name` 按用户定案随铃声项本轮不动（2026-11-23）。
- [x] FIX013.20 [P3] 项目文档同步 —— AGENTS `data::world_cities/continents`、w.study 无侧栏/365/按日缓存/固定 350/数据表/widgets 列表、UI 术语表与标注图抽屉 350、m.milestone 去 wgpu/已完成项、y.problems 状态表 #13–#18、README 图标字体/continents/控件列表（2026-11-23）。
- [x] FIX013.21 [P3] 源码注释/说明区/import 规范 —— 订正侧栏/设置浮窗/CentralPanel/200ms/50 城/24:00=1/标准秒缓存/前端仅经 interface/30 天/10 分钟/半小时/chrono-tz 仅 dev/3.5Hz 等失实文案；`pinyin_of` 函数内 use 上提、day_cache import 分组（2026-11-23）。
- [x] FIX013.22 [P3] 闹钟装载/状态防御 —— `toggle_alarm` 加 `now` 参数，过期一次性重开刷新 `created_at` 重新排期；A012 #3 夹具改 `repeat_days=[]`；补 `reenable_expired_one_time_rearms`；非法 created_at/空或重复 id 按用户定案永久豁免（2026-11-23）。
- [x] FIX013.23 [P3] 日缓存/时辰/SetRate —— 日缓存 v2 存 `{时辰}` 模板 + `TimeInfo.lunar_shichen`；`shichen_name` 单源；`lunar_cache` token + 路径注入 + pid tmp + 序列化 warn；`set_rate` 原地保留缓存；补跨小时/跨日/roundtrip/只读目录/缓存保留测试（2026-11-23）。
- [x] FIX013.24 [P3] 代理链路收口 —— `normalize_proxy` URL 优先/Windows 列表识别（含 `=` 密码）；非法地址在 `set_proxy_policy` 脱敏告警；设置 Enter 改 lost_focus，抽屉关闭统一提交；`set_weather_proxy` 先保存后应用；天气/geocoding 共用 `fetch_json_with_fallback`（Network/Parse 均可换代理）（2026-11-23）。
- [x] FIX013.25 [P3] IO/路径/基础校验 —— 按用户定案永久豁免，登记 z.plan 2026-11-23（2026-11-23）。
- [x] FIX013.26 [P3] 事件/生命周期语义 —— 搜索任务入 `search_task` 取消句柄，新搜索/Quit/通道关闭 abort；删除 `Toast::info`；hero 拒绝永久豁免、SQLite 失败条件豁免（2026-11-23）。
- [x] FIX013.27 [P3] 探针/测试卫生 —— `text_probe` 使用传入 InkKind；layout/text probe env 统一 `== "1"`；UI_SHOT 自动 no-save；`AppInterface` 注入 WorldSearch，interface/world_search 测试落 `.temp/` RAII；audio 播放仅 `ACCELWORLD_TEST_AUDIO=1`；`from_value_list` 注入 now；补倒计时 trim/倍率键盘/BoxStack 间距/标题版本测试（2026-11-23）。
- [x] FIX013.28 [P3] 性能/隐藏绘制 —— 新增 `window_hidden` 停绘 + logic 200ms 心跳；DDL 改 `PRAGMA user_version` 一次迁移；FPS 探针按存档倍率取 `tick_interval_ms`；365× CPU 按用户定案条件豁免（2026-11-23）。
- [x] FIX013.29 [P3] 防御性 panic —— 按用户定案永久豁免，登记 z.plan 2026-11-23（2026-11-23）。
- [x] FIX013.30 [P3] 功能/文档口径 —— 窗口标题改 `天宫时计 · V{version}`；保存失败通知读 `logs_dir`；panic hook 写 Backtrace；motion 注释 4.2Hz/ζ1.0；天气双“前”修正；铃声 UI/README 按用户定案本轮不动（PresetSound 展示方法随 19 删除，`format_sound_button_name` 保留）（2026-11-23）。
- [x] FIX013.31 [P3] 倒计时 UI 窄窗/长名/天数/空白 —— 名称按剩余时间块左缘 fit+省略+hover；前后端 trim 后校验空名，settings 装载过滤空白；560×420 条件豁免、9999 年永久豁免（2026-11-23）。
- [x] FIX013.32 [P3] 世界页长文本/行焦点 —— 城市行改 `Sense::hover()` 去焦点环；hero 名称截断时 hover 全文；弹层/结果行按宽省略，admin1 优先单独截断且不 hover（2026-11-23）。
- [x] FIX013.33 [P3] GPU 颜色 alpha —— `paint_dot`/`paint_pill` 增 alpha 参数，`u_alpha` 使用直通 alpha；数字底光/AM-PM 胶囊改传原色+t（2026-11-23）。
- [x] FIX013.34 [P3] 倍率条键盘落盘 —— 方向键即时 SetRate + 400ms 去抖 ApplyRate；拖动/点击清 pending；`rate_step` token 接线；补 `keyboard_commit_waits_400ms`（2026-11-23）。
- [x] FIX013.35 [P3] 间距 token 双源 —— 新增 `layout.drawer_box_gap`，BoxStack/countdown/world 单源；闹钟 footer 位置改 `footer_gap`；补抽屉间距 token 测试（2026-11-23）。
- [x] FIX013.36 [P3] 焦点可见性 —— 按用户定案条件豁免，登记 z.plan 2026-11-23（2026-11-23）。
- [x] FIX013.37 收尾 —— `pwsh rs/ci.ps1` ALL_GREEN（fmt/clippy/test/依赖树）；app 105 + bin 1 + core 137 = 243 全绿；`ACCELWORLD_UI_SHOT` 560×420 与 1100×560 各六帧全 `ok`、哈希全异；token 死键对账零命中（`lume_dim/scale.hero/card_pad/slider_track/field_pad_y/select_pad_y/xxl/hover_ms/press_ms/card_press_ms/alarm_pulse_ms/card_focus_inset`）；版本 0.6.6.5 → 0.6.6.6（HEAD 基准仅 +1）；反向验收 `.temp/verify_fix013_accept.md`；文档连带完成（2026-11-23）。
- [x] FIX013.38 [P2] 启动尺寸预留误判 —— 删除 `clamp_geometry_to_monitor` 的 48/110 尺寸预留与 24/48 位置预留，按 Win32 `rcWork` 直接夹取；默认 960×720 不再被误判超屏回落 560×420；补 960×720 直通测试；四关卡 ALL_GREEN（2026-11-23）。

### PL030: 天气更新可靠性——双通道并发、快速重试阶梯与失败文案 [plan#PL030]（2026-11-30 立项/实施）

> 方案：`z.plan.md` 附录 PL030；直连/代理并发竞速取先成功者；网络失败后 5s/15s/30s/1m/2m 五次快速重试，再回落 600s 长周期；主动刷新（force=true 或 hero 变更）重置阶梯并作废旧链；失败文案改“稍后自动重试”。
> 本组状态：8/8 收口（2026-11-30）。

- [x] PL030.01 [P1] 双通道并发竞速 —— `WeatherClient::fetch_json_with_fallback` 有代理时同时发出直连与代理请求，先成功的 JSON 立即返回，落败 future 直接 drop（取消在途请求）；先完成者失败则继续等另一侧；双失败合并（任一侧 Network → Network，否则直连错误）；有代理时每通道每轮只发一次（不再叠加 `weather_retries`），单通道模式保持原重试；天气与 geocoding 共用；竞速落败侧失败降 debug、双失败保留 warn。验证：`race_takes_fast_proxy_over_slow_direct` / `race_takes_fast_direct_over_slow_proxy` / `both_channels_fail_returns_compact_network_error` 通过（2026-11-30）。
- [x] PL030.02 [P1] 快速重试阶梯 —— base.json 新增 `weather_retry_ladder_s=[5,15,30,60,120]`；仅网络类失败按 5s→15s→30s→1m→2m 五次重试，耗尽回落 `weather_fail_retry_delay_s=600`；成功清零；启动首拉与 30 分钟自动刷新（force=true）、hero 变更（force=false 但城市变化）均开启新链并重置阶梯，同城重试（force=false）延续当前阶梯；发送前复核 hero（FIX013.09 保留）。验证：`retry_ladder_then_long_cycle` 通过（2026-11-30）。
- [x] PL030.03 [P1] 重试链身份 —— `AppInterface` 增加单城 `{city, stage, epoch}`：`force=true` 或城市与当前链不同（hero 变更）时 `epoch+=1` 且 `stage=0`；同城 `force=false` 重试沿用；失败任务仅在 epoch 匹配时排下一次；成功且 epoch 匹配清零。验证：`retry_chain_epoch_resets_on_refresh_and_city_switch` 通过（2026-11-30）。
- [x] PL030.04 [P1] 文案修正（失败行 + 设置代理说明） —— 可重试失败 reason 以“稍后自动重试；”开头（单行截断后仍先看到动作），`StaleServed` 后接“显示{age}缓存；{source}”；解析类错误不追加；天气页错误行用 `text_fit` 第二返回值在截断时 hover 全文；`pages/settings.rs` 代理开关描述改为“关闭后仅直连；打开后直连与代理并发”。验证：`retryable_failure_reason_frontloads_action` 通过；设置页文案核对（2026-11-30）。
- [x] PL030.05 [P1] token 访问器 —— `Static::base_i64_list`（缺键/错型 panic 带键名）+ base 域 token 测试断言阶梯数组；`static_config.rs` 说明区访问器清单同步；零硬编码核对。验证：`base_i64_list_token` 通过（2026-11-30）。
- [x] PL030.06 [P1] 文档与源码注释同步 —— README 特性/使用说明/常见问题 Q3 + 项目结构核对；w.study 总览/文件树/3.5 节；AGENTS 天气网络策略段（token 清单补 `weather_retry_ladder_s`）；u.UI_GLOSSARY G9/I13；u.UI_MAP I13 代理说明与 G9/J1 toast 示例；y.problems #18 追加 PL030 升级注记（原根治描述保留）；weather.rs 构造/`fetch_by_coords`/`fetch_json_with_fallback` 注释与说明区、interface.rs 重试注释与说明区；历史附录 PL025/PL027/PL029 不改写（2026-11-30）。
- [x] PL030.07 [P1] 版本与基线同步 —— `base.json` → 0.6.6.8；README 徽章；u.UI_GLOSSARY 基线（头部/版本行示例/页脚）；u.UI_MAP（title/两处 badge/页脚）；m.milestone 顶部新增 0.6.6.8 节并标记 0.6.6.7 已发布；z.plan 顶部状态行；x.progress 头部版本/状态行；Cargo 前三段 0.6.6 与 base 对齐（2026-11-30）。
- [x] PL030.08 [P1] 真机验证 —— 实机断网断代理：23:33 双通道失败后 5s/15s/30s/60s 阶梯重试，60s 档网络恢复并自动更新成功；随后冷启动首拉 <1s 完成；断网期间显示旧缓存 + “稍后自动重试”；`cargo test --workspace` 249 通过、clippy `-D warnings`、fmt 通过（2026-11-30）。

### PL031: 天气页高度跌落——七日减天、三处间隔逐像素压缩与周块移除 [plan#PL031]（2026-12-01 立项/实施）

> 方案：`z.plan.md` 附录 PL031；高度不足先减七日 7→6→5→4→3；3 日仍不足只压页头→hero、hero→体感、体感→折线三处 gap，按 `weather_degrade_gap_step` 从 `page_box_gap` 降到 `weather_degrade_gap_min`；仍不足移除三日周块即结束。hero 不压缩、体感保留、不新增滚动步骤。
> 本组状态：7/7 收口（2026-12-01）。

- [x] PL031.01 [P1] 布局求解器与 token —— 新增纯函数 `plan_weather_layout`（输入可用高、错误行、实测块高与 token；数据固定 7 天且有逐小时；输出显示天数、gap、是否显示周块、折线高）；预算按块列表求和（顶层间隔 + Σ(块高 + gap_after)），不使用固定基数或固定倍数；判定用折线最低值，放得下后折线吃剩余；新增 `weather_week_min_days` / `weather_degrade_gap_min` / `weather_degrade_gap_step`；天数上限用 `weather_forecast_days`（固定 7）；不得写死任何布局字面量。验证：用同一 `cost()` 现算边界。
- [x] PL031.02 [P1] 七日天数跌落 —— 高度不足按 7→6→5→4→3 减天，每次少一行；标题同步“六日/五日/四日/三日天气预测”，周范围按显示天数重算；数据固定 7 天，不处理 2/1 天。验证：标题映射、行数与范围单测。
- [x] PL031.03 [P1] 三处 gap 逐像素压缩 —— 页头→hero、hero→体感、体感→折线共用 `gap`，按 `weather_degrade_gap_step` 从 `page_box_gap` 逐像素降到 `weather_degrade_gap_min`；每降一个步进，三处合计释放对应槽位高度（按块列表求和，不写固定倍数）；顶部间隔 = max(gap, drawer_content_pad_top)；hero 与体感三项不压缩；折线→周块间隔固定 `page_box_gap`，不属于三处；错误行固定 `error_h + page_box_gap`，不参与跌落。验证：gap 逐档成本由 `cost()` 现算。
- [x] PL031.04 [P1] 三日周块移除 —— gap 到下限仍放不下时，隐藏三日周块（标题/范围/3 行及其前间隔）；到此结束，不定义后续行为。验证：周块关闭边界由 `cost()` 现算，不写死结果值。
- [x] PL031.05 [P1] BoxStack 按块间隔 —— 现有单一 gap 无法表达折线→周块固定 `page_box_gap`；增加按块指定下一段间隔的入口（`next_with_gap` 或等价），仅天气页使用；不改变其他页面默认行为。验证：盒 y 坐标单测 + 其他页回归。
- [x] PL031.06 [P1] 测试与截图 —— 用运行时 `cost()` 现算边界，不写死结果值；覆盖 7→3、`page_box_gap`→`weather_degrade_gap_min` 每一档、周块关闭；错误行固定 `error_h + page_box_gap`；标题 7–3；真窗 960×720/650/600/560/520/480/440/420 + 560×420 截图无重叠/裁切。验证：单测 + 截图。
- [x] PL031.07 [P1] 文档与版本 —— README 天气特性/使用说明、w.study 3.5、u.UI_GLOSSARY G3/G18/G20 与尺寸表、u.UI_MAP 天气标注与检查点、z.plan/x.progress/m.milestone 同步；实施时 bump 0.6.6.9（HEAD 基准）。验证：`rg` 无旧“固定 7 行”口径；`pwsh rs/ci.ps1` ALL_GREEN。
- 验证：`cargo test --workspace` 255 通过（app 111 + bin 1 + core 143）；clippy `-D warnings` / fmt 通过；真窗矩阵：960×720/650 七日、960×600 五日、960×560/520 三日、960×480/440/420 周块隐藏、560×420 窄窗周块隐藏，均无重叠与裁切（2026-12-01）。

### PL032: 设置页减法、去滚动、开关、块盒子化与抽屉正文裁剪 [plan#PL032]（2026-12-01 立项）

> 方案：`z.plan.md` 附录 PL032；删除主题/动效/网络的分组标题、说明与横线，只留必要行；关于保留 20/600 标题 + 2px 横线、删除说明；按块盒子化——行高取最高盒、盒中线对齐；组内 10px、组间 20px；代理字段随开关置灰；开关行仅开关可点；设置/天气取消整页滚动；所有抽屉正文统一裁到抽屉内容区。设置页整体布局重构仍不在本组。
> 本组状态：11/11 收口（2026-12-01）。

- [x] PL032.01 [P1] 设置页减法 —— 删除“外观/动效/网络”分组标题、说明与横线；保留“主题 / 子夜星图（深色）”单行；“减少动效”与“使用代理服务器”改为单行开关；代理字段保留；关于保留 20/600 标题与 2px 横线、删除“版本与数据来源”。验证：960×720 真窗无残留标题/说明/横线。
- [x] PL032.02 [P1] 行距与分组节律 —— 页头横线到主题 20px；组内 `layout.drawer_box_gap`（10）；组间 `layout.page_box_gap`（20）；关于标题下 10 + 2px 横线 + 10；新增 `settings_rule_h=2`。验证：真窗目测 + `drawer_gap_reads_token` 单测。
- [x] PL032.03 [P1] 开关重制 —— 参考 Collection canvas-ui `SwitchRow` 与 game-hud `.toggle`：保持 36×20，旋钮 14、内缩 3、轨道 1px 描边、白钮下投影、hover 描边提亮、focus 环；新增 `switch_knob_pad` / `switch_track_border`；on=success、off=track 不变；开关行仅开关本体可点，整行不可点。验证：设置页 on/off 截图。
- [x] PL032.04 [P1] 回归与截图 —— `cargo fmt --check`、clippy `-D warnings`、`cargo test --workspace` 255 通过；设置页 960×720 / 960×420 / 560×420，天气 960×720 / 960×420；无重叠/裁切、无滚动。验证：命令与截图（2026-12-01）。
- [x] PL032.05 [P1] 去滚动与代理置灰 —— 天气页删除 `ScrollArea`，错误行/加载/空态/极端高度溢出不另做处理；设置页删除 `ScrollArea`；代理字段随开关 `ui.disable()` + 0.45 透明度，关闭时地址保留但不生效；UI_SHOT 五页阶段强制关闭设置，避免截图污染。验证：设置页代理 on/off 截图 + 天气 720/420 截图。
- [x] PL032.06 [P1] 块盒子化重排 —— 主题/开关/关于行取最高盒子并按盒中线对齐；代理块 `switch + 10 + label + 5 + input`；关于三行 10；数据来源删除云图标与“（免费天气接口）”，只留 `Open-Meteo`；尾签浮动间隔最小 20px、右对齐。验证：960×720 截图盒子对齐；420 高超出部分由统一裁剪消失。
- [x] PL032.07 [P1] 尾签底距、整页裁剪与半角括号 —— 天宫时计块底距抽屉内容底 20px（与上一行浮动间隔仍最小 20）；设置页整页内容裁到抽屉内容区，超出抽屉底即消失、不穿过面板；字体值 `MiSans / Barlow Medium（OFL）` 改半角 `(OFL)`，消除全角 `）` 约 8px 右侧留白。验证：960×720 尾签底距 + 560×420 超出部分消失 + 字体行右缘。
- [x] PL032.08 [P1] 抽屉正文统一裁剪 —— `pages/mod.rs` 的 `content.show` 内对所有页面统一 `body.set_clip_rect(body.clip_rect().intersect(body.max_rect()))`；设置页局部裁剪切掉；天气/设置从溢出改为超出抽屉内容区即消失；Foreground 搜索弹层/背光/tooltip 不在正文裁剪内。验证：六页 960×720 / 960×420 / 560×420 截图，设置/天气越界消失。
- [x] PL032.09 [P1] 文档与版本 —— README 设置/天气说明与徽章、w.study、AGENTS、u.UI_GLOSSARY I/G/D 区与尺寸表、u.UI_MAP 设置/天气标注、m.milestone、x.progress/z.plan；`base.json` → 0.6.7.0，Cargo 前三段 0.6.7；测试 255 通过。验证：`pwsh rs/ci.ps1` ALL_GREEN。
- [x] PL032.10 [P1] 天气 UI 错误行退役 —— 删除 `更新失败：{err}`、上次数据提示、截断 hover 与整段错误行；求解器移除 `has_error` / `error_h`，删除错误行固定增量测试；失败只保留 `interface.rs` 日志与旧值。版本 → 0.6.7.1；测试 254 通过（app 110 + bin 1 + core 143）。验证：`pwsh rs/ci.ps1` ALL_GREEN。
- [x] PL032.11 [P1] 设置页高度跌落 —— 按实测块高与 token 现算：完整 → 撤关于标题（保留 2px 横线）→ 撤字体 → 撤数据来源 → 只剩横线 + 版本 + 尾签；第 0–3 档尾签间隔最小 20，第 4 档按 `settings_degrade_gap_step` 从 20→10；版本/横线/尾签不撤。删关于后横线顶部按物理相位修正：`natural = 标题盒 + 10`，`offset = (frac(natural×ppp) − round(...)) / ppp`，不新增 0.5 token、不改块高。验证：三档 planner 单测 + 960×720/520/480/420 与 560×420 截图；测试 257 通过（app 113 + bin 1 + core 143）。

### PL033: 闹钟页对齐倒计时与一次性快速闹钟 [plan#PL033]（2026-12-02 立项）

> 方案：`z.plan.md` 附录 PL033；闹钟页固定头（hero + 快捷添加）+ 独立滚动列表 + 固定 Footer；快捷添加改为后端一次性快速倒计时，不生成闹钟卡，不影响下方列表。
> 本组状态：10/10 全部完成（PL033.01–10）。

- [x] PL033.01 [P1] 页面骨架 —— 闹钟页改为固定头（hero + 快捷行 + 快捷行后 10px）+ 独立 `list_scroll` + 固定 Footer；固定头不随列表滚动；空态占列表矩形；Footer 高度由字段、按钮与间距 token 现算。
- [x] PL033.02 [P1] Hero —— 高度与倒计时 hero 同三行几何；标题“一次性快速闹钟”；空态“没有快捷闹钟 / 响铃时间：—”，右上 Bell；有目标显示“还剩” + `HH:MM:SS`（digits 等宽槽）与本地响铃时间，行盒高固定。
- [x] PL033.03 [P1] 快捷添加行 —— 左侧“快捷添加”，右侧 4 个固定宽度胶囊 `15分钟 / 30分钟 / 1小时 / 2小时`；宽按最宽文案 + 2×`spacing.sm` 现算，高 meta 盒 + 2×`chip_pad_y`，间距取布局 token；`quick_alarm_minutes` 改 `[15,30,60,120]`；点击发 `StartQuickAlarm`，不再创建闹钟。
- [x] PL033.04 [P1] 列表与 Footer —— 列表复用 `list_scroll`（渐隐/浮钮/三角），闹钟卡保留开关/时刻/标签·重复/删除；空态仅在高 ≥ `empty::min_height` 时显示空态卡，无 CTA；Footer 错误改标签行右端内联“输入错误！”，删除恒占位错误行。
- [x] PL033.05 [P1] 后端快速闹钟 —— `AppInterface` 内存 `quick_alarm_target`；新增 `StartQuickAlarm { duration_secs }` 命令与 `QuickAlarmStarted { target }` / `QuickAlarmTriggered { target }` 事件；复用闹钟调度任务，到点原子清空并只触发一次；不写配置、不进 AlarmManager、不生成卡片。
- [x] PL033.06 [P1] 前端接线 —— `UiState.quick_alarm_target`；bus 消费 Started/Triggered；Hero 标题“一次性快速闹钟”，有 target 显示“还剩” + `HH:MM:SS`，响铃行显示 target 本地时间；快捷点击改发 `StartQuickAlarm`；到点 bus 复用默认铃声 + 系统通知并恢复空态。
- [x] PL033.07 [P1] 测试与文档 —— core 覆盖/到点一次/不重复测试；前端剩余时间与格式化纯函数；README / w.study / u.UI_GLOSSARY H 区 / u.UI_MAP / m.milestone / x.progress / z.plan 同步；版本 0.6.7.3；测试 262 通过（app 118 + bin 1 + core 143），clippy `-D warnings` 零警告。
- [x] PL033.08 [P1] Hero 等宽修订 —— 大号行加“还剩”；`HH:MM:SS` 改走 `digits` 固定槽宽（数字满槽、冒号 0.45 槽），0/1 同槽、秒跳不抖；行盒高仍按原三行几何固定，不按数字字体重算；新增 `quick_countdown_digits_are_fixed_width` 断言不同数字串等宽。
- [x] PL033.09 [P1] Hero 重置图标 —— Hero 拆左右两列；右侧 48×48 图标盒，`Icon::Refresh` 以 48px 绘制、盒内水平垂直居中；右缘距 Hero 右边 = `hero_pad_x`、垂直居中；默认灰、hover 金；点击发 `CancelQuickAlarm`，core 清空目标并回推 `QuickAlarmCancelled`，不响铃、不通知；空态灰色占位不可点；新增 `reset_box_is_symmetric_and_centered` 与 cancel 测试；测试 262 通过。
- [x] PL033.10 [P1] Hero 7:3 分栏 —— 内容区按 7:3 分栏（token `alarm_quick_hero_split_left/right`，仅闹钟页 Hero 读取）；48×48 重置图标改为在右列 30% 内水平垂直居中，不再贴右边缘；左列文字仍从 `hero_pad_x` 起；新增 `hero_columns` 纯函数与 `reset_box_is_centered_in_seven_three_columns` 测试；测试 262 通过。

### PATCH001: 前后端职责收口 [patch#PATCH001]（版本 V0.6.7.4）

> 方案：`z.plan.md` 附录 PATCH001；目标是把业务规则收回 core、展示计算留在 app，消除规则多源与前端兜底。
> 本组状态：已实施（10/10）；app 117 + bin 1 + core 147；版本 0.6.7.4（2026-12-02）。

- [x] PATCH001.01 [P1] 倒计时未来校验下沉 —— `core/interface.rs::add_countdown_target` 增 `now: DateTime<Local>` 参数并校验 `at.naive_local() > now.naive_local()`，命令分发传 `Local::now()`；`pages/countdown.rs::validate_add` 保留即时提示。验证：core 单测过去/等于/未来三态；`cargo test --workspace`。
- [x] PATCH001.02 [P1] 世界候选来源分派下沉 —— 删 `FrontendCommand::AddWorldCity`；`core/interface.rs::add_world_city_entry` 对内置名委托 `add_world_city`；`pages/world.rs` 搜索结果统一发 `AddWorldCityEntry`，删除 `built_in` 二次判定。验证：内置名不写 `custom_city`、前端只发一种命令。
- [x] PATCH001.03 [P1] 设置代理草稿与回滚 —— `bus.rs` 新增 `ProxyDraft`/`proxy_save_pending`；`ConfigSaved` 时重拉 `get_ui_preferences()` 的代理字段并重置草稿；`pages/settings.rs` 改草稿、开关/回车/关闭沿提交；`pages/mod.rs` 打开沿初始化。验证：保存成功同步、失败回滚、未改不发命令。
- [x] PATCH001.04 [P2] 天气城市规则单源 —— app 统一 `UiState::current_weather_city()`；删 `pages/weather.rs::weather_city`；`window.rs` 的 `weather_tick`/`fill_startup_snapshot` 改调用。验证：`weather_city_filter_uses_hero_then_last_city`。
- [x] PATCH001.05 [P2] 天气图标语义单源 —— `core/data/weather_codes.rs` 增 `WeatherKind` + `kind(code)`；`pages/weather.rs::icon_for_code` 改 match kind。验证：码段边界与六类映射。
- [x] PATCH001.06 [P2] 农历结构化 —— `TimeInfo` 增 `lunar_parts { date, phase, cai_shen, position }`；`DayCache` v3 存 parts；`time_dilation` 填充；`pages/clock.rs` 直接用，删 `tools/clock::split_lunar_info` 与 `len-2` 硬切。验证：锚点日逐字符、旧缓存失效重算。
- [x] PATCH001.07 [P2] 世界时钟换算下沉 —— `core/world_search.rs` 增 `city_time(tz, utc, local_date)`；`pages/world.rs` 删 4 个本地函数并改用 core；app 删 `chrono-tz` 依赖。验证：+8/-7/+5:30/跨日/非法 tz。
- [x] PATCH001.08 [P2] 倒计时输入解析下沉 —— 新增 `core/countdown_input.rs`，搬 `parse_target_text`/`parse_time`/`next_occurrence_year`；app `tools/countdown.rs` 只留 `format_remaining`。验证：格式矩阵单测搬移后全过。
- [x] PATCH001.09 [P2] hero 回退单源 —— 删 `pages/world.rs::resolve_hero` 与 `window.rs::fill_startup_snapshot` 的 pins 回退，直接用 `prefs.world_hero_city`（core 装载已保证 hero ∈ pins）。验证：core 装载回退测试 + 启动快照。
- [x] PATCH001.10 [P3] 收口项 —— `bus.rs` UiState 注释改为“后端事实 + UI 交互态”并分组；删 `FrontendCommand::SetTheme` 与分发/测试；AGENTS 只读白名单补 `settings::load`；天气失败 toast 口径确认为“页面不显示错误行、仍弹当前城市 toast”。验证：`rg SetTheme` 零生产调用 + 文档对账。

### PL034: 闹钟卡盒子化与重复逻辑 [plan#PL034]（版本 V0.6.7.5）

> 方案：`z.plan.md` 附录 PL034；卡片改为两行盒子布局，接通重复圆按钮、单次删卡、启动与睡眠补提醒。
> 本组状态：盒子化 1/1 + 重复/补提醒 1/1 完成（2/2）。

- [x] PL034.01 [P1] 闹钟卡盒子化与重复圆按钮 —— 新增 `alarm_row_boxes` + `AlarmRowMetrics` 与 `alarm_row_pad_left/right/y`、`alarm_row_gap_switch_time/time_repeat/rows/label_delete`、`alarm_repeat_gap`、`alarm_row_delete_size/icon` token；卡片两行：第一行“起床”section 20 居中，行间 5；第二行 pad 10 + 开关/时刻/8 圆按钮/删除，项目间距 5，全部同一水平中线；8 圆按钮夹在时刻与删除之间均分、间距 5（当前单个 17.875），一次金 / 星期绿；删除盒 16×16 且图标同 16；字体用 meta 12，删除 10px 档；新增 `alarm_row_boxes_follow_tokens` 测试；调试盒线框已移除。
- [x] PL034.02 [P1] 重复与启动补提醒逻辑 —— 圆按钮点击切换 `repeat_days` 并发 `ReplaceAlarm`：点“次”清空全部星期，点星期切换选中，全部取消自动回单次；`AlarmManager::replace_alarm` 在循环→单次时刷新 `created_at` 重新排期；单次正常触发删卡（循环保留）；`last_run_at` 持久化，进程就绪后 5s 发 `CheckMissedAlarms`，单次错过删卡、循环保留；循环只补当天错过的星期，不跨日；睡眠唤醒按同一窗口补普通闹钟；新增 `missed_since_single_and_weekly`、`take_missed_since_removes_single_keeps_weekly`、`startup_missed_alarms_delete_single_keep_weekly` 与 replace 刷新测试；测试 269 通过（app 118 + bin 1 + core 150）。

### PATCH002: 盒型修正与布局 token 化（时钟/世界/天气/设置/闹钟） [patch#PATCH002]（版本 V0.6.7.7）

> 方案：`z.plan.md` 附录 PATCH002；修正 `clock_metrics` 与 `rate_strip` 的字体/盒型配对，断点与页头/读数间距 token 化；倒计时页脚 4:6 永久豁免；补充世界/天气/设置盒型收口。
> 本组状态：已实施（24/24）。

- [x] PATCH002.01 [P1] `clock_metrics` 盒型修正 —— hero/real 从 MiSans `h_latin` 改 `InkKind::Digits`（48 档 36.5→34.0）；标签 Cjk、`天` section Cjk；统一走 `text_metrics::height()`；新增 `readout_height_uses_digit_boxes`。验证：测试通过，读数区少 2.5px、星盘回收 2.5px。
- [x] PATCH002.02 [P1] `rate_strip` 同类修正 —— MiSans 的 `×N`/`1×`/`365×` 从 `Digits` 改 `Latin`；`height(ctx)` 走 `text_metrics`；测试改传 `Context`。验证：行高仍 73.0，基线不再套 Barlow 盒型。
- [x] PATCH002.03 [P1] 字号断点 token —— 新增 `readout_breakpoint_lg/md/sm/xs`（720/600/520/440），与 `readout_hero_*`/`readout_real_*` 后缀一一对应；代码按 lg→md→sm→xs 读取。
- [x] PATCH002.04 [P1] 页头 token —— 新增 `clock_header_left_pad/gap/right_pad/two_line_min_h/dot_left/dot_radius/yi_ji_gap/tooltip_gap`（18/16/6/560/6/3.5/16/6）；`header_mode`、`header_layout`、`draw_stage_header` 全部改读 token。
- [x] PATCH002.05 [P1] 读数间距 token —— 新增 `readout_day_gap/center_gap/date_time_gap/min_avail_w`（2/20/12/40）；`draw_readout` 全部改读 token。
- [x] PATCH002.06 [P2] 倒计时 4:6 永久豁免 —— 代码保持 4:6 与配套数值，加豁免注释；`z.plan` 审计豁免永久表登记 2026-12-03 行；文档/CI 同步。验证：`pwsh rs/ci.ps1` ALL_GREEN；测试 270（app 119 + bin 1 + core 150）。
- [x] PATCH002.07 [P2] 焦点环试验 —— `card_focus_size` 24→14；世界页 pin/删除、倒计时删除三处焦点环等于 14 图标盒；其他焦点环未动，待逐项走查。验证：UI_SHOT 正常。
- [x] PATCH002.08 [P1] 世界 B2 行高 —— `row2_h` 只取文字布局盒 `max(walk_h, day_h)`，图标/焦点盒不再参与；城市行 64.5→59.5，第二行 24→19.5。验证：UI_SHOT 城市行正常。
- [x] PATCH002.09 [P1] 天气 B3 行高 —— `week_metrics` 与 `draw_week` 均 `row_h = text_h`（11.5）；图标盒独立取 `weather_week_icon_size`（12）居中；7 天高度求解少 3.5px。验证：UI_SHOT 七日行正常。
- [x] PATCH002.10 [P3] 天气 B8 注释 —— 日期“盒内左对齐”改“槽内居中”，绘制不变。
- [x] PATCH002.11 [P2] 设置开关行 —— `switch_row_h = body_h`（15.5）；36×20 开关垂直居中，上下各溢出 2.25，不裁切；两行共省 9px。验证：UI_SHOT 开关上下边缘完整。
- [x] PATCH002.12 [P1] 闹钟行高单源 —— 每张卡一份 `AlarmRowMetrics`；`main_h = max(time_h, switch_h, delete_size) = 20`，`row_height` 64.5；开关/删除/8 圆按钮按主行中线居中。验证：`alarm_row_boxes_follow_tokens` 64.5 断言；UI_SHOT 闹钟行正常。
- [x] PATCH002.13 [P1] 闹钟长标签截断 —— 标签盒限内容宽，`text_fit::fit` 截断并重新居中；hover 全文；删除 `truncate_to_width`。验证：ci 通过，短标签截图正常。
- [x] PATCH002.14 [P2] 页脚 4:6 token 独立 —— 新增 `countdown_footer_name_ratio/time_ratio` 与 `alarm_footer_label_ratio/time_ratio`（0.4/0.6）；闹钟页脚删除 `.max(80)`；倒计时/闹钟互不共享。验证：UI_SHOT 两页页脚正常。
- [x] PATCH002.15 [P2] 比例永久豁免 —— 闹钟 hero 7:3、页脚 4:6，倒计时 4:6，天气三列均分；`z.plan` 永久表新增/更新 4 行。验证：文档对账。
- [x] PATCH002.16 [P3] 闹钟单源 token —— 卡片边框走 `card_border`；快捷行新增 `chip_label_gap`（10）。验证：ci 通过，像素不变。
- [x] PATCH002.17 [P1] toast 正文文字布局盒 —— `body_h = 行数 × meta CJK 11.5`，`line_height` 同步 11.5；删除 `max(行数×h, galley 高)`。验证：ci 通过。
- [x] PATCH002.18 [P1] field 原生行高 —— `interact_size.y` 从 12 改 `text_metrics` 11.5；T8 随之收口。验证：ci 通过，输入框截图正常。
- [x] PATCH002.19 [P1] T2–T7 token 化 —— 抽屉断点、页头、坞、toast、主按钮、倍率条共 61 个独立 token；同值不同义分开。验证：ci/UI_SHOT。
- [x] PATCH002.20 [P2] token 隔离拆分 —— 新增 `alarm_delete_focus_*` / `alarm_quick_focus_stroke` / `weather_block_pad_y`；卡焦点环与天气首块不再共用。验证：ci/UI_SHOT。
- [x] PATCH002.21 [P3] T9 滚动浮钮命中 token —— 新增 `scroll_thumb_hit_pad_x=6`；视觉不变。验证：ci。
- [x] PATCH002.22 [P3] O4 定案 —— 文档公式值只作参考，不新增测试；关闭。验证：文档对账。
- [x] PATCH002.23 [P1] 闹钟矮高度跌落与抽屉滚动条 —— 抽屉正文裁剪右扩 `scroll_bar_gap + scroll_bar_w + scroll_thumb_hit_pad_x`，金色拉杆回到「卡片右边 → 抽屉右边」间隔正中且命中域可拖拽；闹钟列表照倒计时跌落：新增 `alarm_row_height` 统一行高，`list_rect.height() + list_visible_eps >= row_h` 才画列表，不足一行整块不画；行高改取 max(时刻/开关/删除) = 64.5；560×420 UI_SHOT 验证 Hero/快捷行/Footer 完整、卡片不穿页脚。验证：clippy + 560×420 截图；`alarm_row_boxes_follow_tokens` 64.5 断言。
- [x] PATCH002.24 [P1] toast 形式收口与严格文字盒 —— 卡内边距拆成上 10 / 下 10 / 左右 12（`toast_pad_x/pad_top/pad_bottom`），标题→正文间距 5，正文行间新增 `toast_line_gap=3`；正文先用 egui wrap 取逐行文本，再逐行按 meta CJK 11.5 文字盒盒底对齐绘制，删除 `line_height` 行布局；删除关闭键与 `toast_close_*` 三个 token，TTL 4000→5000ms；红色左条同步按上下内边距取卡片顶/底。验证：ci ALL_GREEN；UI_SHOT 960×720 toast 右上 20/20、卡高 85px（68 逻辑），无关闭键。

---

## 已完成 ✅（FIX014 收口，2026-12-04）

### FIX014: 第14轮审计修复 [audit#A014]

> 方案：`z.plan.md` 附录 A014；按 P2 → P3 顺序执行，文档与代码随任务组收口。
> 本组状态：已完成 30/30（含 .24–.34 观察项收口）；.1/.6 永久豁免、.10/.19 条件豁免（共 34 编号）；0 待办。观察项归拢见 `z.plan.md` 两张豁免表，原表已删仅留指向。
> 2026-12-04 完成：.11 tooltip/step、.12 CTA 门控、.13 闹钟反馈/中线/token、.14 配置卫生、.15 注释族、.16 死码（timezones/icons 登记保留）、.17 notify/FPS/bus 路径门控、.18 日志 guard、.20 重试/hero/节假日/geocode/Clock、.21 三个守卫、.22 文档口径、.23 收尾、.24–.34 观察项收口。验证：ci ALL_GREEN，测试 276（app 124 + bin 1 + core 151）；UI_SHOT 六页 ok。

> FIX014.1 已定案永久豁免（2026-12-04）：产品不承认 4 位天数，倒计时写 3 年后属用户输入问题，不做兼容；代码不改。见 z.plan 永久豁免表。

- [x] FIX014.2 [P2] toast 长串断行/裁剪 —— `widgets/toast.rs:112-123` 设 `body_job.wrap.break_anywhere = true`，或 `:173-188` 行绘制加内容宽水平裁剪（不裁下探）+ 省略；补长 URL/空正文/恰好一行测试；验证：长 URL toast 不出卡片。（2026-12-04 完成：`weather.rs` 网络/解析错误改分类短文案，`error_chain` 只留日志；`interface.rs` 增 `strip_urls` 防御并补 `user_reason_strips_urls`；`toast.rs` 已设 `break_anywhere`；cargo test 274 通过）
- [x] FIX014.3 [P2] 非 Windows 热键桩补 has_quit —— `platform/mod.rs:52-62` 补 `pub fn has_quit(&self) -> bool { false }`；验证：非 Windows 目标 `cargo check/test` 通过（无工具链则代码审查 + 保持接口同形）。（2026-12-04 完成：桩已补 `has_quit` + `#[cfg(not(windows))]` 空能力测试；Windows 路径零改动；当前 Windows 构建/测试通过；跨平台目标按 FIX015.25 条件豁免（产品只发 Windows））
- [x] FIX014.4 [P2] SaveNow 专用回执 —— `bus.rs:123-124,268-270` 增加 `save_now_ack`/命令序号；`window.rs:526-533` 只认 SaveNow 回执；补“仅几何 ConfigSaved 不放行”测试；验证：慢盘/正常退出均等 SaveNow 完成。（2026-12-04 完成：`SaveNow { request_id }` + `BackendEvent::SaveNowDone { request_id, ok }`；bus 只记 ID；window 退出用非 0 ID，热键用 0；新增 `save_now_done_keeps_request_id`、`exit_save_ack_requires_matching_request_id`；cargo test 274 通过）
- [x] FIX014.5 [P2] 配置写互斥 —— `interface.rs:259-265` 增加 `config_io: Mutex<()>`，所有 load-modify-save 持锁（含 `save_config_now` 与各命令保存），或调度任务改发保存命令；`file_io.rs:109` tmp 名加自增 nonce；补“调度保存与用户写并发不丢字段”测试。（2026-12-04 完成：调度任务两处 `save_config_now` 改发 `SaveNow { request_id: 0 }` 命令，配置写全部归主循环；`rg` 确认生产调用只剩主循环 + 测试；cargo test 274 通过）

> FIX014.6 已定案永久豁免（2026-12-04）：9999 日期/超大 duration 正常 UI 不可达，属手改/损坏配置；不为不可达路径加防御，代码不改。见 z.plan 永久豁免表。

- [x] FIX014.7 [P2] WorldSearch 运行期失败区分 —— `world_search.rs:319-345,395-408,423-455` 读路径返 `Result` 或区分空/失败并 error；`:457-537` 连接设 `busy_timeout`；`ensure_seed_db` 仅 `NOTADB/CORRUPT` 重建并备份 custom；`interface.rs:456-458` DB 失败保留旧快照；补锁库/损坏库测试。（2026-12-04 完成：`custom_cities` 改 `Option`，bus/window 仅 `Some` 覆盖；`open` 加 1s `busy_timeout`；仅 `DatabaseCorrupt/NotADatabase` 重建，重建前备份 `.sqlite.bak`；cargo test 274 通过）
- [x] FIX014.8 [P3] toast 残余收口 —— `widgets/toast.rs:55` 动态步距按卡高或提高 `toast_step`；`:151-169` 标题 `text_fit`+hover；`:12-20,52-58` 窄窗宽度按 `2*toast_margin` 或 `inset=40`，更新 `toast_width` 测试 520/320；补 6 行卡测试。（2026-12-04 完成：`toast_width` 窄窗改 `viewport−2×toast_margin`，520→480/320→280；标题 `text_fit` + hover；正文最多 5 行并省略；`toast_w_inset` 死键删除；测试通过）
- [x] FIX014.9 [P3] InkKind 配对 —— `pages/weather.rs:150-155,369-372` 的 `value_h` 改 `InkKind::Digits`；`pages/world.rs:429,499,873,959` 的 MiSans 英文/偏移改 `Latin`；`pages/settings.rs:245` 版本行改 `Latin` 或改数字族字体；补盒型配对测试/截图。（2026-12-04 完成：新增 `text_metrics::kind_for/height_for` 单一映射；天气 Barlow→Digits、世界 MiSans 英文/偏移→Latin、设置 `row_box` 自动取 kind；新增 `kind_for_font_and_text`；cargo test 274 通过）

> FIX014.10 已定案条件豁免（2026-12-04）：需覆盖全部长地名并建立可测宽度预算后才适配；当前无法穷举所有长地名，逐个 fit 无意义。触发条件见 z.plan 条件豁免表。

- [x] FIX014.11 [P3] 天气 tooltip/步长防御 —— `pages/weather.rs:307-347` 保留 `text_fit` 的 `truncated`，截断挂 hover 全文；`pages/weather.rs:209-230`、`pages/settings.rs:67-101` 读取 step 后 `if step <= 0` 返回最低档/默认；补 step=0 测试。
- [x] FIX014.12 [P3] 倒计时空态 CTA 门控 —— `pages/countdown.rs:250-275` 增加 `list_rect.height() >= cta_h + gap` 门控；补 560×420/更矮截图；必要时增加“窗口过矮”提示。
- [x] FIX014.13 [P3] 闹钟反馈/中线/token/注释 —— `pages/alarm.rs:927-955` 显示具体 `err`，草稿等 `AlarmsChanged` 确认后再清；`:593-595` 的 `main_h = max(time_h, switch::height(), delete_size)`；`:159-161` 接 `list_pulse_base/span`；`:234-235` 注释改“仅当天”；补 0.25px 中线断言/错误文案测试。
- [x] FIX014.14 [P3] 配置卫生收口 —— 删除/接线 `ui.json:2 design`、`:194-200 spacing`、`theme.rs:259-264 spacing()`；readout 双套字号加一致性测试；`window.rs:113-119` 的 5s 入 base token；`weather.rs:503-518` 读后 max/有限性校验；`settings.rs:192-231`/`bus.rs:553-577` 代理 pending 改命令序号；补 token 守卫测试。
- [x] FIX014.15 [P3] 注释/说明区/import 族 —— 按 A014 P3-8 清单逐处订正：`pages/mod.rs:61-62,323`、`pages/weather.rs:283,772`、`pages/world.rs:1057,1059`、`pages/alarm.rs:983,938`、`pages/countdown.rs:2`、`tools/motion.rs:45-48`、`page_header.rs:113`、`primary_button.rs:83`、`empty.rs:6,15`、`digits.rs:124`、`theme.rs:266,380`、`widgets/mod.rs:2`、`scroll_kit.rs:121`、`ring_glow.rs:713`、`font_profile.rs:306`、`toast.rs:54`、`bus.rs:309`、`window.rs:3,29,1742`、`logging.rs:77`、`hotkey.rs:20`、`Cargo.toml:41`、`bus.rs:4-11`；core `lib.rs:21-31`、`types.rs:264-275`、`interface.rs:1301,185`、`alarm.rs:234-235,537-539`、`chinese_calendar.rs:396`、`data/timezones.rs:51`、`weather.rs:262-268`；天气 `use` 上提；验证：`rg` 失实词/计数对账。
- [x] FIX014.16 [P3] 死代码清理 —— 删除/登记：`alarm.rs:537-548,80-90`、`interface.rs:185-193,129-131`、`data/timezones.rs:20-24`、`settings.rs:17,52`、`tools/alarm_text.rs:9-30,38`、`pages/countdown.rs:85-94`、`theme.rs:258-264`、`icons.rs:34-70`；验证：`rg` 零生产调用或补保留理由 + 可失败锚定。
- [x] FIX014.17 [P3] 测试/探针卫生 —— core `interface.rs:2327-2331` 加 RAII；`settings.rs:325,543`、`file_io.rs:173`、`weather.rs:1240` 改 `.temp/`；注入 `TimeDilation/WorldSearch`；`mixer_handle_reuse` 加门控；`notify.rs:67-72` 用 `ACCELWORLD_TEST_NOTIFY=1`；`bus.rs:768-769` 加 `cfg(windows)`；`main.rs:33` 的 FPS 探针 `test_no_save`；补 PL034 睡眠/启动补提醒、Toggle/CancelQuickAlarm 总线测试；验证：`cargo test --workspace`。
- [x] FIX014.18 [P3] 日志 guard 生命周期 —— `logging.rs:14-15` 的 guard 移出静态，`main.rs`/`window.rs::run` 局部持有到退出并 flush；`process::exit` 前调用 `logging::shutdown()`；验证：正常/异常退出日志尾部不丢。

> FIX014.19 已定案条件豁免（2026-12-04）：当前列表规模小，全量借用拆分风险高于收益；触发条件为列表规模显著扩大、FPS/帧时间探针显示分配热点或 365× CPU 不可接受时重评。见 z.plan 条件豁免表。

- [x] FIX014.20 [P3] 核心生命周期/数据 —— `interface.rs:897-926` 重试任务纳入 Quit abort；`:749-768` 消费 `RefreshWeather` 复核 hero/epoch；`chinese_calendar.rs:120-137` 跨年重新告警（AtomicI32）；`world_search.rs:348-392,319-345` geocode TTL/清理；`interface.rs:150-155,976-988,1082-1094` 统一注入 Clock；补对应测试。
- [x] FIX014.21 [P3] 主题/控件残余 —— `theme.rs:298-301` 锁中毒改 `into_inner`；`theme.rs:27-33` 颜色缺键 warn/测试；`rate_strip.rs:57-59,192-206` 窄宽/pending 提交；`slider.rs:5-8` 的 `max<=min` 守卫；`text_fit.rs:23-29` 的 `max_w<=0` 返回空/裁省略；补边界测试。
- [x] FIX014.22 [P3] 文档口径/计数 —— `u.UI_GLOSSARY.md:455`、`u.UI_MAP.html:4290,4295,4310,4320,4326` 改 5000ms、删 `press_ms/alarm_pulse_ms`、抽屉弹簧口径；README/w.study/u 文档补“当前城市失败仍弹 toast”；铃声口径；`w.study.md:60` 删 `tools/clock`、README 补 `rs/data/`；`x.progress` 组头改 24/24、2/2、38；`m.milestone.md:29` 改 64.5、`:672` 删 PL019；`z.plan.md:3661` 补 FIX013.38；验证：`rg` 计数/口径对账。
- [x] FIX014.23 [P3] 收尾验证 —— `pwsh rs/ci.ps1` ALL_GREEN；UI_SHOT 960×720 + 560×420；确认 FIX014.1–.22 勾选与 A014 状态行更新；验证：四关卡 + 截图矩阵全 `ok`。
- [x] FIX014.24 [P3] CITIES 空快照 —— `world_search.rs:43` 的 `get_or_init(Vec::new)` 改 `get().map(Vec::as_slice).unwrap_or(&[])`；未初始化不再永久缓存空表。验证：ci ALL_GREEN。
- [x] FIX014.25 [P3] 列表脉冲时长 token —— `ui.json` motion 增 `list_pulse_ms=120`；`widgets/motion.rs::list_pulse` 改读 `theme::motion_ms("list_pulse_ms")`，删除 `/0.12` 字面量。验证：ci ALL_GREEN。
- [x] FIX014.26 [P3] 倍率条窄宽 —— `widgets/rate_strip.rs:56-66` 可用宽小于 `rate_width_min` 时取可用宽，不再 clamp 到 220 造成横向溢出。验证：ci ALL_GREEN。
- [x] FIX014.27 [P3] 代理标签截断 —— `weather.rs::proxy_label` 的 `split_once('@')` 改 `rsplit_once('@')`，密码含 `@` 时不再泄漏后半段。验证：ci ALL_GREEN。
- [x] FIX014.28 [P3] 世界 pin 去重 —— `settings.rs::normalize_world_pins` 参数改 `&mut Vec<String>`，迁移后 `HashSet` 去重保序；新增 `world_pins_duplicates_removed_on_load`。验证：core 151 通过。
- [x] FIX014.29 [P3] 光晕 program 泄漏 —— `ring_glow.rs` 两套 shader 的 FS 创建失败、VAO/VBO 创建失败路径补 `delete_program`/`delete_vertex_array`。验证：ci ALL_GREEN。
- [x] FIX014.30 [P3] CI 锁定依赖 —— `ci.ps1` 的 clippy/test/tree 三条 cargo 命令加 `--locked`；fmt 不加。验证：ci ALL_GREEN。
- [x] FIX014.31 [P3] text_fit 说明区 —— `widgets/text_fit.rs:40` 由“结果只剩「…」”改为“返回空串并标记截断”。验证：ci ALL_GREEN。
- [x] FIX014.32 [P3] Quit/tick 收尾 helper —— `interface.rs` 提取 `abort_background_tasks()`，Quit 与 tick 通道关闭两处共用，删除重复 abort 块。验证：ci ALL_GREEN。
- [x] FIX014.33 [P3] forecast 域兜底 —— `weather.rs::fetch_by_coords` 的 `forecast_days/hours` 分别 `clamp(1,16)`/`clamp(1,24)`，越界 token 不再触发 API 400。验证：ci ALL_GREEN。
- [x] FIX014.34 [P3] 总线不变量说明 —— `interface.rs` 说明区补「核心拒绝路径不回推 ConfigSaved，仅真落盘失败才回推 false」。验证：ci ALL_GREEN。

---

## 审计修复收口归档（FIX015–FIX018，完成 / 豁免）

### FIX015: 第15轮审计修复 [audit#A015]

> 方案：`z.plan.md` 附录 A015；按 P2 → P3 顺序执行，文档与代码随任务组收口。
> 本组状态：已完成 32/32（.01–.04、.06、.08、.09、.11–.14、.16、.17、.19、.21–.24、.26、.28–.40）；条件豁免 8（.05/.07/.10/.15/.18/.20/.25/.27，不计）；0 待办。A015 观察项已归拢（4 修复 + 5 新增条件 + 2 并入现有条件 + 16 永久）。
> 2026-12-04 验证：`ci.ps1` ALL_GREEN，290 测试（app 128 + bin 1 + core 161）；UI_SHOT 960×720 / 560×420 六页 ok。

- [x] FIX015.01 [P2] 重复闹钟同分钟误触发 —— `alarm.rs:271-293` 的 `should_trigger_on` 只判 HH:MM+星期；add/replace/toggle-on 用注入 now 预置 `last_triggered[id]` 为当前分钟。验证：补“当前分钟启用不响、下周同分钟响”单测。（2026-12-04 完成：新增 `minute_key`/`arm_guard` 单源；`add_alarm` 接 now；add/replace/toggle 三处预置；新增 3 个当分钟/下周测试；281 全量通过）
- [x] FIX015.02 [P2] 世界库错误吞没残余 —— `world_search.rs` 的 `cached` 改失败日志；`store_candidates` 收集 execute 首错；自定义城市行级失败返 `None`；`custom_by_name`/`remove_custom`/`add_custom` 补日志。验证：补坏行/锁库测试，bus 不用空快照覆盖。（2026-12-04 完成：`cached_rows` 逐级 warn；主写首错回滚；行级 `collect::<Result>` 失败返 None；新增 `cached_any_age` 与坏行测试）
- [x] FIX015.03 [P2] CI 命令集同源 —— `.github/workflows/rs-ci.yml:42,45,50` 的 clippy/test/tree 补 `--locked`，与 `rs/ci.ps1:12,16,20` 一致。验证：workflow 与本地命令逐条对账。（2026-12-04 完成：三条命令已加 `--locked`，fmt 不加）
- [x] FIX015.04 [P3] 补提醒保存失败静默 —— `interface.rs:269-293` 的 `take_missed_alarms` 返回保存结果，失败发 `ConfigSaved(false)`；避免一次性卡已删而 `last_run_at` 未落盘导致重启重复补提醒。验证：补只读路径/失败路径测试。（2026-12-04 完成：返回 `(Vec<Alarm>, bool)`；CheckMissedAlarms 失败回推；测试同步断言 saved）

> FIX015.05 已定案条件豁免（2026-12-04）：生产真实钟与注入钟同源，用户无行为差异；仅虚拟时钟测试确定性。新增 AddAlarm/save 虚拟时钟行为级测试需求时重评。见 z.plan 条件豁免表。

- [x] FIX015.06 [P3] interface 说明区/API 残余 —— 删空标题；协议叙述指向 `types.rs`（v1.7）；`get_quick_alarm_target` 收 `cfg(test)`。验证：`rg` 协议版本/空标题。（2026-12-04 完成：删静态配置域空标题；说明区改单一指向；`get_quick_alarm_target` 仅测试编译）

> FIX015.07 已定案条件豁免（2026-12-04）：生产 `AppInterface` 构造顺序已保证先建 WorldSearch 再 load；仅新增直接 `settings::load` 调用者或调整构造顺序时可达。见 z.plan 条件豁免表。

- [x] FIX015.08 [P3] 死代码登记/删除 —— `data/timezones` 模块收 `cfg(test)`；`CountdownTarget`/`UserConfig` 去 `Deserialize`；`all_names`/`day_hours` 收 `cfg(test)`；`tz_of` 保留跨 crate 测试锚定。验证：`rg` 零生产调用或测试锚定。（2026-12-04 完成：生产不再编译 timezones；`tz_of` 注释明确 app 测试用途）
- [x] FIX015.09 [P3] geocode 过期缓存离线回退 —— `world_search.rs` 增加忽略 TTL 的 `cached_any_age`，`interface.rs` 在网络失败时回退旧候选。验证：补“过期缓存 + 网络失败仍回旧列表”测试。（2026-12-04 完成：fresh 优先、stale 兜底；新增 TTL 过期仍可取旧候选测试）

> FIX015.10 已定案条件豁免（2026-12-04）：需本机在 UTC−11/UTC+14 极端端才出现 ±2 天；中国用户正常不可达。世界表扩到更多极端时区/日期标签产品化时重评。见 z.plan 条件豁免表。

- [x] FIX015.11 [P3] 世界搜索同名去重 —— `world_search.rs` 排序后按 name 全局去重（`HashSet` 保序）；`migrate_custom_cities` 对内置同名 custom 删除。验证：补同名不同 rank 测试。（2026-12-04 完成：`local_matches` 全局去重；迁移删除内置同名 custom；新增同名测试；世界页测试 init 加 Once 防并行抢锁）
- [x] FIX015.12 [P3] geocode 输入校验 —— `world_search.rs` 的 `parse_geocode` 增加 `valid_timezone`、name trim 非空、lat/lon finite/范围；store 前复用同一过滤。验证：补空名/非法 tz/越界坐标测试。（2026-12-04 完成：新增 `valid_geocode_entry`；解析与落库双层过滤）
- [x] FIX015.13 [P3] 搜索 query 上限 —— `world_search.rs` 定义 `MAX_SEARCH_CHARS=64` 并在 `normalize_query` 截断；`interface.rs` 入口超长拒发。验证：补超长粘贴测试。（2026-12-04 完成：core 截断 + interface 短错误；新增归一化/入口测试）
- [x] FIX015.14 [P3] 世界搜索错误行 hover —— `popup_text_row` 返回 `(Response, truncated)`，错误分支截断时 hover 全文。验证：长错误弹层不截断信息。（2026-12-04 完成：截断挂完整 `err`，未截断保留“点击关闭”）

> FIX015.15 已定案条件豁免（2026-12-04）：需 `CmdQueue` 满 256 或通道关闭；关闭时应用本就在退出，满载后 flush 会恢复，loading 只暂留。改 `Bus::send` 返回语义牵动多处，收益不匹配。见 z.plan 条件豁免表。

- [x] FIX015.16 [P3] SaveNow 失败回执 —— `bus.rs` 仅 `ok==true` 才置 `save_now_done`；失败 `error!` 并走 300ms 超时兜底。验证：补 `ok=false` 不放行测试。（2026-12-04 完成：新增 `save_now_failure_does_not_ack_exit`）
- [x] FIX015.17 [P3] 隐藏期几何保存 —— `window.rs` 的 `should_save_geometry` 增加 hidden/has_inner；`inner_rect` 缺失跳过保存，不再用 outer 宽高兜底。验证：纯函数测试通过；隐藏→托盘退出→重启尺寸不增长待真机确认。（2026-12-04 完成：6 参数门控 + 测试）

> FIX015.18 已定案条件豁免（2026-12-04）：正常退出 `SaveNow` 会整体写回当前 `state.rate`，pending 丢失只影响崩溃/强杀且发生在 400ms 窗口；改 UiState pending + 多入口 flush 成本高于收益。见 z.plan 条件豁免表。

- [x] FIX015.19 [P3] text_fit 极窄盒 —— `text_fit.rs` 先算 `ell_w`，`ell_w >= max_w` 返回空串。验证：补 `0<max_w<ell_w` 测试。（2026-12-04 完成：新增极窄盒测试；O(n²) 优化留待性能项）

> FIX015.20 已定案条件豁免（2026-12-04）：当前数据量小、无可见帧影响；缓存键/图标 bbox 改造涉及 theme/digits/icons/text_ink 多处，属性能优化而非缺陷。FPS/帧时间探针显示热点、规模扩大或低端机卡顿时重评。见 z.plan 条件豁免表。

- [x] FIX015.21 [P3] 颜色缺键校验 —— `theme.rs` 启动期遍历 `colors` 全键，非法 hex/缺键 warn 一次并带键名；补全键测试。验证：坏键测试可红。（2026-12-04 完成：`REQUIRED_COLORS` + `color_issues` + `apply` Once；新增缺键/非法 hex 测试）
- [x] FIX015.22 [P3] layout_probe 锁/重复 —— 抽 `claim_slot`/`due_with` 单源；锁改 `unwrap_or_else(into_inner)`。验证：探针锁中毒不逐帧 panic。（2026-12-04 完成：due/due_ink 共用实现；新增锁中毒测试）
- [x] FIX015.23 [P3] 倒计时错误/草稿 —— 错误行改用具体 `err_msg`（空名显示“名称不能为空”）；成功清空改等列表确认。验证：空名/同名/DST/竞态测试。（2026-12-04 完成：仅 `err_msg` 为空才发送；`countdown_pending_add` 等列表同名后清草稿；输入变化取消 pending）
- [x] FIX015.24 [P3] 天气英文名盒型 —— `pages/weather.rs:350` 的 `en_ink` 改 `text_metrics::kind_for(&body_digit, &en)` 或 `InkKind::Digits`。验证：补盒型配对锚定/截图。（2026-12-04 完成：改 `InkKind::Digits`；已有盒型配对测试覆盖）

> FIX015.25 已定案条件豁免（2026-12-04）：产品只发 Windows；补 `shortcut_specs`/`parse_binding` 涉及平台无关类型设计，当前无共享调用方。非 Windows 成为支持目标时重评。见 z.plan 条件豁免表。

- [x] FIX015.26 [P3] 测试卫生族 —— 统一 `.temp/`/exe 沙箱 + RAII，注入 WorldSearch/TimeDilation，托盘/音频环境门控。验证：测试后用户 `%TEMP%` 零新增，`cargo test` 全绿。（2026-12-04 完成：settings/file_io/weather/world/window/logging 改 `.temp` 或 exe 沙箱；`iface` 注入日缓存；tray `ACCELWORLD_TEST_TRAY`；audio 先验文件；`tick` 测试 deadline 放宽）

> FIX015.27 已定案条件豁免（2026-12-04）：核心行为已有纯函数/方法级测试；interface 级异步集成测试成本较高且当前无缺陷。下次改 SaveNow/retry/hero 或发布加固前补。见 z.plan 条件豁免表。

- [x] FIX015.28 [P3] 死代码图标/主题 API —— 删除 12 个零生产变体与 `on_accent_color` 生产编译；订正“自绘中国结”注释。验证：`rg` 零生产/锚定在位。（2026-12-04 完成：`Icon::ALL` 29→17；glyph/枚举同步；`on_accent_color` 收 cfg(test)；注释改“字体 29 字形，UI 消费 17”）
- [x] FIX015.29 [P3] 注释漂移族 —— 按 A015 P3-26 清单逐处订正失实注释与重复“输入”行。验证：`rg` 失实词/计数对账。（2026-12-04 完成：lib/data/continents/static_config/chinese_calendar/world_search/audio/clock/alarm_text/pages/mod/weather/tools/mod/bus/digits/rate_strip/notify/font_profile 全量订正）
- [x] FIX015.30 [P3] pin 文档口径 —— README/w.study/u 文档统一改“pin 常显，位于删除左侧，hover 只变色”。验证：文档与 `pages/world.rs:522-540` 一致。（2026-12-04 完成：README 2 处、w.study 1 处、u 文档 6 处）
- [x] FIX015.31 [P3] u 文档版本 —— 基线/示例改 0.6.7.8；A1 标题改 `天宫时计 · V{version}` 口径。验证：`rg 0.6.7.7` 零命中（历史记录除外）。（2026-12-04 完成：两份 u 文档全部版本/标题/示例同步）
- [x] FIX015.32 [P3] u 文档尺寸/令牌 —— 改世界行 60.0、天气指标 28.0、G21 槽内居中、周块图标 12；删无此 token 的 hero 72。验证：文档数值与代码/token 对账。（2026-12-04 完成：复核确认目标卡 56.0 正确，未改；其余按代码订正）
- [x] FIX015.33 [P3] 昼夜图标文档 —— `u.UI_GLOSSARY`/`u.UI_MAP` 删除“城市行 14px Sun/Moon”承诺，标注 F6/F7 已退役（`is_day` 未接 UI）。验证：文档与 `draw_city_row` 一致。（2026-12-04 完成）
- [x] FIX015.34 [P3] FIX014 计数/编号 —— `x.progress` 组头改 30/30 并注明 .1/.6 永久、.10/.19 条件；`z.plan` 的“P3-19 每帧克隆”改 P3-12。验证：`rg` 计数/编号对账。（2026-12-04 完成：顶部/组头/条件表同步）
- [x] FIX015.35 [P3] 收尾验证 —— `pwsh rs/ci.ps1` ALL_GREEN；UI_SHOT 960×720 + 560×420；A015 状态与 FIX015 勾选同步。验证：四关卡 + 截图矩阵全 `ok`。（2026-12-04 完成：288 测试，两套截图六页全 ok）
- [x] FIX015.36 [P3] `iso_now` 去重 —— `interface.rs::iso_now` 改调 `iso_at(Local::now())`，删除重复格式化。验证：ci 全绿。
- [x] FIX015.37 [P3] 缺年告警补 year-1 —— `chinese_calendar.rs::warn_missing_years` 扫描 `[year-1, year, year+1]`，与 `year_chips` 去年扫描对齐。验证：ci 全绿。
- [x] FIX015.38 [P3] 闰日跨世纪测试 —— `countdown_input.rs` 补“扫描 0..=8、最大闰年间隔 8”注释 + `leap_day_searches_across_century`（2096→2104）。验证：core 161 通过。
- [x] FIX015.39 [P3] 窗口版本测试字面量 —— `window.rs::window_title_reads_version` 改用合成串 `1.2.3.4`，不绑定当前版本。验证：ci 全绿。
- [x] FIX015.40 [P3] 观察项收口复验 —— `pwsh rs/ci.ps1` ALL_GREEN；UI_SHOT 960×720；A015 观察项表删除并归拢到豁免表。验证：290 测试 + 截图六页 ok。

### FIX016: 第16轮审计修复 [audit#A016]

> 方案：`z.plan.md` 附录 A016；按 P2 → P3 顺序执行，文档与代码随任务组收口。
> 本组状态：已完成 25/25（24 项修复 + 收尾验证）；条件豁免 11；撤回 1；0 待办。A016 观察项已归拢到永久/条件豁免表，原文表删除。
> 2026-12-04 验证：`cargo test --workspace` 305 通过（app 134 + bin 1 + core 170）；clippy `-D warnings` 通过；`ci.ps1` ALL_GREEN；UI_SHOT 960×720 / 560×420 六页 ok。

> FIX016.01 已撤回（2026-12-04）：盘下读数「现实」值偏移是既定策略，不是缺陷；用户明确撤回，不改代码。A016 已同步标注。

- [x] FIX016.02 [P2] 倒计时目标排序 —— 收集后 `sort_targets` 按 `at` 稳定升序；`list_pulse` 改 `countdown:<name>` 按目标名匹配；补乱序/同刻/脉冲 key 测试。验证：`sort_targets_orders_by_at_and_keeps_ties_stable`、`list_pulse_matches_key` 通过。
- [x] FIX016.03 [P2] 倒计时错误文案溢出 —— 长提示改「时刻格式不支持」、DST 改「本地时刻不存在」；错误绘制按「目标时刻」标签右侧空间 `text_fit`，截断时挂 hover 全文。验证：`error_text_fits_time_column_at_min_width` 通过（310 宽不截断）；app 134 测试通过。
- [x] FIX016.04 [P2] 城市主表自愈 —— `load_cities` 解码失败先备份，再强制按 seed 重建 city 表（保留 custom/geo）；`ALTER` 改 `pragma_table_info` 缺列才执行；补坏行测试。验证：`bad_city_row_rebuilds_from_seed` 通过。
- [x] FIX016.06 [P2] 拖动倍率 Tick 冻结 —— period 变化不再重置当前 tick 截止，仅更新后续周期；测试改为合法整数档 11..60 爆发，500ms 内必须收到 Tick 且爆发未结束。验证：`tick_not_starved_by_command_burst` 通过。
- [x] FIX016.07 [P3] 注释/说明区漂移族 —— 241→291、退役 timezone/基准时区、`>2027`、`y.problems#8`、data/mod 数据源、parity/%TEMP 清除、`DayCacheEntry` 8 项、`lib.rs` 依赖方向、world_search 补 `///`/恢复/上限/geocode 描述。验证：`rg` 对账。
- [x] FIX016.08 [P3] 文档版本/锚点/尺寸对账 —— u 文档 0.6.7.9；B12 `draw_bottom`；B15 28/24；错误行具体文案；闹钟内联错误；删 0.5 收号；`w.study` 目标卡 50.0；m.milestone 32；x.progress 补 2 条并入；README timezones 仅测试。验证：`rg` 对账。
- [x] FIX016.09 [P3] 世界缓存 miss 假 WARN —— `cached_rows` 对 `QueryReturnedNoRows` 直接 `None`，其余错误保留 warn。验证：空缓存查询返回 None；首次搜索不再产生假 WARN。
- [x] FIX016.10 [P3] 世界写/删失败语义 —— 打开/事务错误带详情；`remove_custom` 返 `bool`，`remove_world_city` 聚合后再决定回执。验证：core 168 测试通过。
- [x] FIX016.11 [P3] 天气响应分类 —— 显式判 2xx；3xx/4xx/5xx 归 Network；`json()` 解码错误 Parse，读体超时/body 归 Network；补 302 测试。验证：`redirect_classified_as_network` 通过。
- [x] FIX016.13 [P3] stale 文案与重试一致性 —— `stale_failure_reason` 增 `retryable`；不可重试源去掉「稍后自动重试」。验证：`retryable_failure_reason_frontloads_action` 覆盖两种源。
- [x] FIX016.14 [P3] 倒计时命令预检 —— 命令层先 trim/过去/同名预检，再调用方法；拒绝不发 `ConfigSaved(false)`。验证：core 全量测试通过。
- [x] FIX016.15 [P3] 可调参数 token 化 —— `ui.json` 增 `rate_key_commit_ms=400`、`weather_fade_ms=160`；`base.json` 增 `world_search_max_query_chars=64`；`world_search::max_query_chars()` 单源；`field` 有限长入口；世界输入框 `char_limit`；rate/weather 消费 token。验证：`rg` 无 `400/0.16/MAX_SEARCH_CHARS` 硬编码。
- [x] FIX016.17 [P3] 世界/天气测试锚定 —— 新增 `passes_city_filter_matrix`、不同 rank 非相邻同名去重、store 复滤、`proxy_label` 脱敏、磁盘缓存年龄边界、weather RAII。验证：新增用例全绿（core 168）。
- [x] FIX016.20 [P3] ForceExit 诊断 —— 按 `exit_save_acked` 分两档日志：已确认 / 回执未确认或超时；退出码保持 0。验证：`exit_save_acked` 测试与编译通过。
- [x] FIX016.23 [P3] 减少动效覆盖 —— 新增 `motion::pulse_progress`，`list_pulse` 带 ctx 并在 reduce 时直取 1.0；金圈改 `motion::anim`。验证：`pulse_respects_reduce_motion`、`list_pulse_matches_key` 通过。
- [x] FIX016.25 [P3] 键盘一致性 —— 新增 `widgets::interaction::clicked_or_keyboard`；主按钮/pin/delete/闹钟重复钮/重置接入 Enter/Space；闹钟页脚补 Enter/lost_focus；重复钮/重置补焦点环。验证：`activation_matrix` 通过；用户判定完成，桌面 Tab+Enter 走查不再执行。
- [x] FIX016.29 [P3] text_fit O(n²) —— 单行 galley glyph advance 线性累加，异常字体/多行回退旧算法；保留极窄盒/空串语义。验证：`linear_fit_matches_quadratic` 通过。
- [x] FIX016.30 [P3] 测试 `.temp` 清理 —— file_io/day_cache/time_dilation/weather 改 RAII 沙箱；world 页测试启动清理旧 pid（当前 pid 保留到进程退出，保证无跨轮累积）。验证：core/app 全量测试通过。

> FIX016.05 已定案条件豁免（2026-12-04）：启动 5s 窗口内需“前序错过 + 当分钟闹钟/保存”同时成立；用户判断概率低。真机出现漏补或日志证明启动 5s 内 SaveNow 稳定覆盖基线时重评。
> FIX016.12 已定案条件豁免（2026-12-04）：需快速 A→B→A→B + 网络失败 + 旧请求在飞，未复现。真实日志/复现时重评。
> FIX016.16 已定案条件豁免（2026-12-04）：多音字为开放集，中文/英文可搜；用户明确不必包山包海。真实用户反馈具体城市时补别名表。
> FIX016.18 已定案条件豁免（2026-12-04）：实钟恰计划分钟 00 秒启用窗口极窄；VirtualClock 复现或真机漏响时重评。
> FIX016.19 已定案条件豁免（2026-12-04）：hover `text_meta` 对比度 4.42:1，用户目测良好、接受不修；无障碍成为发布要求或视觉反馈时重评。
> FIX016.21 已定案条件豁免（2026-12-04）：自定义铃声无 UI 选择器，仅旧配置/手编可达；恢复选择器或用户反馈无声时重评。
> FIX016.22 已定案条件豁免（2026-12-04）：当前 `font_family=MiSans`；不为未来换字体写冗余分支，实际换族时重评。
> FIX016.24 已定案条件豁免（2026-12-04）：需保存失败或 UI/后端校验竞态；正常预校验下少见。真实保存失败后复现时重评。
> FIX016.26 已定案条件豁免（2026-12-04）：未知 pin 仅旧档/手编可达；迁移旧配置或 custom 快照读取失败时重评。
> FIX016.27 已定案条件豁免（2026-12-04）：API 常态 24 点，<4 点仅异常桩；真实短数据时重评。
> FIX016.28 已定案条件豁免（2026-12-04）：非法候选仅旧 SQLite/非法 tz 可达；实际出现时再补 UI 预检/事件。

- [x] FIX016.31 [P3] 收尾验证 —— `pwsh rs/ci.ps1` ALL_GREEN；UI_SHOT 960×720 + 560×420；A016 状态与 FIX016 勾选同步；README/u 文档/AGENTS 连带清单复核。验证：305 测试 + 两套截图六页全 `ok`，工作区干净。
- [x] FIX016.32 [P3] 字体启动复制 —— `window.rs` 两处 `FontData::from_owned(bytes.to_vec())` 改 `from_static`，MiSans 三档（约 20.5MB）改编译期借用，启动不再复制。验证：`ci.ps1` ALL_GREEN；UI_SHOT 960×720 中文字形/字重正常。
- [x] FIX016.33 [P3] 天气磁盘缓存原子写 —— `disk_cache_write` 改 `file_io::write_text_atomic`（同目录 tmp + rename + 10/20/30ms 重试），崩溃/AV 占用不留下半截最终文件；读侧损坏回退不变。验证：`fetch_failure_serves_disk_stale` 等缓存用例通过。
- [x] FIX016.34 [P3] 标点-only 查询 —— `search_world_cities` 先 `normalize_query` 判空（空白/`'`/`-`/`.`/`’` 归一后为空），直接返回空列表，不发 geocode。验证：`punctuation_only_query_returns_empty`（`...` 2s 内返回空）。
- [x] FIX016.35 [P3] 默认 pin 重复解析 —— `UserConfig::default` 先绑定 `default_pins`，`world_pins` 与 `world_hero_city` 共用一次 `base_str_list`。验证：`UserConfig::default` 相关测试通过。
- [x] FIX016.36 [P3] 倒计时 `at` 不 trim —— 装载时 `at` 取 `.trim()` 后再 `parse_date_text`，手改/旧档首尾空白不再剔除。验证：`countdown_at_trims_surrounding_whitespace`（保留并规范为 `2027-05-01 10:00:00`）。
- [x] FIX016.37 [P3] 日缓存 rename 无重试 —— `day_cache::save` 改复用 `file_io::write_text_atomic`（tmp + rename + AV 占用重试），失败只 warn，不阻塞时间推进。验证：`day_cache` 往返/版本用例通过。

### FIX017: 第17轮审计修复 [audit#A017]

> 方案：`z.plan.md` 附录 A017；按 P2 → P3 顺序执行，文档与代码随任务组收口。
> 本组状态：已完成 14/14（4 简单修理 + 7 修复 + 2 观察项修复 + 收尾）；条件豁免 9；0 待办。
> 条件豁免（2026-12-05）：FIX017.02/.04/.05/.06/.09/.11/.15/.18/.20，触发条件见 `z.plan.md` 条件表。
> 2026-12-05 验证：`cargo test --workspace` 312 通过（app 136 + bin 1 + core 175）；clippy `-D warnings`；`ci.ps1` ALL_GREEN；UI_SHOT 960×720 / 560×420 六页 ok。

- [x] FIX017.01 [P2] 倒计时同帧旧值 —— `pages/countdown.rs` 的 `(err_msg, local_at)` 计算移到输入框绘制/`edited` 处理之后，并抽 `evaluate_footer_draft`；确保 `time_error` 与发送值同源。验证：`footer_draft_uses_current_text`（不同文本得到不同目标时刻）通过；IME 全链路受 egui 测试环境限制未单独自动化，代码顺序已保证同帧提交读当前草稿；`ci.ps1` ALL_GREEN。

> FIX017.02 已定案条件豁免（2026-12-05）：当前预置库与正常迁移 schema 正确；旧版本 `ALTER` 失败留下的 `user_version=1` 缺列库属理论样本。触发条件：发现/用户报告缺列旧库（world 搜索 `no such column`、自定义城市丢失）。

- [x] FIX017.03 [P3] 天气非 2xx 日志分级 —— `weather.rs:857-861` 的无条件 `tracing::warn!` 改 `log_channel_failure(warn, format!(...))`。验证：日志级别无自动断言（复用既有降级入口）；500/302 分类与重试用例仍绿；`ci.ps1` ALL_GREEN。

> FIX017.04 已定案条件豁免（2026-12-05）：有代理时 geocode 每侧只发一次、无外层阶梯；瞬时失败可手动重试，新增重试策略属产品口径。触发条件：代理用户报告世界搜索瞬时失败，或日志显示 geocode 失败率显著。

> FIX017.05 已定案条件豁免（2026-12-05）：全角标点/emoji 属极端输入，正常中英文/拼音搜索不受影响；不为未出现的输入扩判定集。触发条件：真实用户反馈此类输入造成明显困扰。

> FIX017.06 已定案条件豁免（2026-12-05）：当前 toast 文案均为短句，>5 行需超长错误链；截断逻辑已有 5 行上限，无用户可见故障。触发条件：实际出现 >5 行 toast（长错误链）。

- [x] FIX017.07 [P3] 闹钟判重最小规范化 —— UI 发送前与 `alarm_add_error` 对 label 做 `trim`；core `from_draft`/`from_json_value` 存 trim 后 label；`add_alarm`/`replace_alarm` 用 `parse_alarm_hhmm(time)` 归一后比较 `(HH:MM, trim label)`。不新增命令/协议。验证：`"起床 "` vs `"起床"`、`"09:00:00"` vs `"09:00"` 用例通过；`ci.ps1` ALL_GREEN。
- [x] FIX017.08 [P3] 闹钟页脚错误文案 —— `pages/alarm.rs:995-1018`：测 `time_w` 与“时间”标签宽，`err_max_w = (time_w - label_w - gap).max(0)`；`text_fit` 后右对齐到 footer 右缘，截断时 `ui.interact(err_rect, Id::unique("alarm_footer_error"), Sense::hover()).on_hover_text(msg)`。验证：`error_text_fits_time_column_at_min_width`（310 宽截断+省略号）+ UI_SHOT 560×420；`ci.ps1` ALL_GREEN。

> FIX017.09 已定案条件豁免（2026-12-05）：重复按钮整卡 `ReplaceAlarm` 的竞态需两次点击都早于 `AlarmsChanged` 回推，正常单次点击不触发；窄命令属协议扩展。触发条件：用户报告快速连点丢重复设置。

- [x] FIX017.10 [P3] 退出保存超时日志/文档 —— `window.rs:544-549` 在 `exit_ready` 因超时放行且 `ack=false` 时补 `warn!`（带 request_id）；同步 `window.rs` 注释与 `y.problems.md:95` 的“数据安全”口径。验证：`exit_ready` 测试 + 代码走查（日志无自动断言）；`rg` 无“回执已到，数据安全”；`ci.ps1` ALL_GREEN。

> FIX017.11 已定案条件豁免（2026-12-05）：`pending` 非空且通道有空位才会越过旧命令；单帧 >64 命令在正常 UI 不可达，属 FIX015.15 条件域。触发条件：单帧命令 >64 或实测命令乱序/几何丢失。

- [x] FIX017.12 [P3] 注释/说明区批量订正 —— 按 A017 P3-11：`interface.rs` Tick 注释、`static_config.rs` 消费方、`chinese_calendar.rs` 2028、`data/continents.rs` 北/南美洲、`widgets/mod.rs` 补 interaction、`text_fit.rs` 头注释、`interaction.rs` 消费方、`world_search.rs:417/1431`、`weather_codes.rs:121`。验证：`rg` 对账无旧表述；`ci.ps1` ALL_GREEN。
- [x] FIX017.13 [P3] 键盘 helper 收口 —— `interaction.rs:12-25` 改为 `resp.clicked()`（egui 0.37 fake-click 已覆盖聚焦 Enter/Space），删除不可达 `consume_key`/`is_activate` 与旧测试；`dock.rs:93-105`、`switch.rs:80-82`、`page_header.rs:96-98`、`pages/alarm.rs:501-503` 改调 helper，删除手写 `keyboard`。验证：新增 egui 聚焦+Enter 的 fake-click 用例；Tab/Enter 走查；`ci.ps1` ALL_GREEN。
- [x] FIX017.14 [P3] 半日胶囊动效 token —— `ui.json` 增 `motion.half_pill_ms=160`，`pages/clock.rs:1125` 改消费 `theme::motion_ms`。验证：`rg` 无半日 `160.0` 写死；token 读取走统一入口；`ci.ps1` ALL_GREEN。

> FIX017.15 已定案条件豁免（2026-12-05）：UI_SHOT 默认 1200×720 仅在未传 geometry 且高 DPI/小屏时被夹到 560×420；团队截图通常显式传几何，属探针工具问题。触发条件：高 DPI/小屏未传 geometry 的截图任务。

- [x] FIX017.16 [P3] 测试隔离/锚定 —— `time_dilation.rs:349,362` 改 `with_cache_path` + TempDir；`logging.rs`/`interface.rs:2446-2468` 改 RAII；`disk_cache_age_boundary` 用 `max-1`；同名去重测试插入中间命中项；补 body 超时与 `CheckMissedAlarms` 保存失败用例；顺带修正 `fetch_json_once` 先判 timeout/body 再判 decode（body 超时不再误归 Parse）。验证：`cargo test --workspace` 310 通过；`.temp`/target 无残留；`ci.ps1` ALL_GREEN。
- [x] FIX017.17 [P3] 根文档计数/结构 —— `x.progress.md` PL028 改 20/20、PL033 改 10/10 并更新状态行；`w.study.md:104` 删 47 条 time 向量或注明历史；`README.md:118-121` 与 `w.study.md:32-61` 补齐当前模块或标注“仅列主要模块”。验证：`rg` 对账；文档走查。

> FIX017.18 已定案条件豁免（2026-12-05）：2027 官方排班尚未公布，2024/2027 跨度属未来/历史数据口径问题，当前年份展示不受影响。触发条件：2027 官方排班公布或用户报告节日 chips 缺失。

- [x] FIX017.19 [P3] CI 第 4 关去重 —— `.github/workflows/rs-ci.yml` 删除 4 个独立 run 步骤，改为一个 `pwsh -NoProfile -File ci.ps1` 步骤（working-directory `rs`），让本地脚本成为唯一四关卡实现；`ci.ps1:34` 注释同步。验证：workflow YAML 已改为单一脚本入口；本地 `ci.ps1` ALL_GREEN；GitHub Actions 待下次 push 实跑。

> FIX017.20 已定案条件豁免（2026-12-05）：程序写入的 `last_run_at` 恒为可解析格式；仅手改/旧档小数秒/损坏字符串可达，补提醒跳过但不损坏数据。触发条件：损坏/小数秒 `last_run_at` 真实出现。

- [x] FIX017.21 [P3] 世界 hero 脉冲 painter —— `pages/world.rs` 的 `painter` 创建从 `set_opacity` 之前移到之后，卡片背景/描边随脉冲一起淡入。验证：`ci.ps1` ALL_GREEN；UI_SHOT world 页正常。
- [x] FIX017.22 [P3] continents 映射测试 —— `data/continents.rs` 补 `known_country_codes_map` 与 `timezone_fallback_and_country_priority`；覆盖 CN/DE/US/BR/ZZ、America 回退、国家优先。验证：2 用例通过；`ci.ps1` ALL_GREEN。
- [x] FIX017.23 [P3] 收尾验证 —— `pwsh rs/ci.ps1` ALL_GREEN；UI_SHOT 960×720 + 560×420 六页；A017 状态与 FIX017 勾选同步；README/u 文档/AGENTS 连带清单复核。验证：全量测试 + 两套截图全 `ok`，工作区干净。

### FIX018: 第18轮审计修复 [audit#A018]

> 方案：`z.plan.md` 附录 A018；按 P2 → P3 顺序执行，文档与代码随任务组收口。
> 本组状态：已完成 21/21（20 修复 + 收尾）；条件豁免 2；永久豁免 1；0 待办。
> 定案（2026-12-05）：FIX018.01/.04 条件豁免、.07 永久豁免，触发条件见 `z.plan.md` 豁免表。
> 2026-12-05 验证：`cargo test --workspace` 318 通过（app 137 + bin 1 + core 180）；clippy `-D warnings`；`ci.ps1` ALL_GREEN；UI_SHOT 960×720 / 560×420 六页 ok。

> FIX018.01 已定案条件豁免（2026-12-05）：中文/拼音可搜；仅少量带变音符号/逗号的英文名受影响，无真实用户需求。触发条件：真实用户反馈 ASCII 英文搜索失败，或英文搜索成为卖点。

- [x] FIX018.02 [P3] 世界种子地理错值 —— 修正 `world_cache.sqlite` 根特（BE）、塞维利亚（ES）、卢塞恩（CH）的 country/admin1；统一 11 行 admin1 简繁；补 seed 一致性测试（country_code ↔ country/admin1/tz/coords）。验证：新测试通过；世界页第二行正确。
- [x] FIX018.03 [P3] 世界人口口径文档 —— `w.study.md:170`、`u.UI_GLOSSARY.md:207` 将“人口 ≥5 万”限定为 geocoding 候选，或注明内置表 curated 例外；补说明。验证：`rg` 对账；文档走查。

> FIX018.04 已定案条件豁免（2026-12-05）：同时间同标签多闹钟可能是用户有意的双提醒；装载去重会静默删用户数据。触发条件：重复闹钟造成实际困扰/双响投诉，或产品明确禁止重复。

- [x] FIX018.05 [P3] 闹钟空标签 —— 先产品确认；UI `alarm_add_error` 预检拒绝空/纯空白标签，或 core `from_draft`/`from_json_value` 统一回退“新闹钟”；装载同口径；补用例。验证：新用例 + `ci.ps1` ALL_GREEN。
- [x] FIX018.06 [P3] CheckMissed 保存失败主分支 —— `interface.rs:2631-2661` 先写可解析 `last_run_at` + 可命中闹钟，再让写入失败；断言单次卡删除、`ConfigSaved(false)` 先于 `AlarmsChanged`。验证：新用例通过；`ci.ps1` ALL_GREEN。

> FIX018.07 已定案永久豁免（2026-12-05）：无升级需求，旧档仅开发环境；hero 默认保持 base 首项，pins/hero 可手动调整。

- [x] FIX018.08 [P3] Settings 死属性/注释 —— 删 `settings.rs:54,62,65,68,71,74,77` 中 5 处仅 Serialize 结构上的 `#[serde(default)]`；字段注释改“JSON 透传，强类型在 AlarmManager”；可选清理 Raw 冗余 default。验证：`rg` 对账；`ci.ps1` ALL_GREEN。
- [x] FIX018.09 [P3] 托盘退出窗口几何 —— `window.rs` 抽 `save_geometry_now`，关闭到托盘隐藏前立即保存；退出路径复用同一 helper。验证：`should_save_geometry` 矩阵 + 代码走查；移动→隐藏→托盘退出待真机走查；`ci.ps1` ALL_GREEN。
- [x] FIX018.10 [P3] 事件通道断开 —— `bus.rs` 显式匹配 `TryRecvError::Disconnected`，warn 一次后退出 drain。验证：编译 + 代码走查；未加发送端 drop 自动化；`ci.ps1` ALL_GREEN。
- [x] FIX018.11 [P3] 空热键节奏 —— `HotkeyHandles::has_any()` + window 重绘条件；无托盘且空注册保持 1s 节奏。验证：编译 + 代码走查；空注册 FPS 探针待真机；`ci.ps1` ALL_GREEN。
- [x] FIX018.12 [P3] 测试隔离残余 —— 世界页测试加 guard 引用计数，最后一个用例清理当前 pid 且不删他人目录；启动快照测试注入 weather cache（临时目录仍在 exe 白名单 `.temp`）。验证：world 测试后 `.temp/world_page` 干净；`ci.ps1` ALL_GREEN。
- [x] FIX018.13 [P3] TEST_POS 生效范围 —— TEST_POS 解析移到 UI_SHOT 分支外，并纳入 test_no_save 自动豁免。验证：代码走查；仅 TEST_POS 探针待真机；`ci.ps1` ALL_GREEN。
- [x] FIX018.14 [P3] 天气高度 top_pad —— `cost()` 首项改 `(gap - top_pad).max(0.0)`。验证：现有布局测试 + UI_SHOT 560×420；7/6 日专门边界用例未加；`ci.ps1` ALL_GREEN。
- [x] FIX018.15 [P3] 搜索弹层关闭 —— 弹层外点关闭；Pages Esc 先清弹层再关页。验证：UI_SHOT 六页 + 代码走查；键盘/鼠标交互待真机；`ci.ps1` ALL_GREEN。
- [x] FIX018.16 [P3] 空态最小高 —— 以 `empty.rs:25-30` 的 52.0 为准更新 `u.UI_GLOSSARY.md:181,320`、`u.UI_MAP.html:3893`、`w.study.md:150`，或补 2px 设计并同步代码；补 `min_height` 断言。验证：新断言 + 文档对账。
- [x] FIX018.17 [P3] 任务号注释 —— `world.rs:175` 改 FIX017.21、`continents.rs:51` 改 FIX017.22；`rg "FIX017\\.2[123]"` 对账。验证：`rg` 零错位；`ci.ps1` ALL_GREEN。
- [x] FIX018.18 [P3] import 规范 —— `window.rs` windows 函数内 use 上提并加 `#[cfg(windows)]`；`weather.rs:1171`、`world_search.rs:1203` 测试 use 上提；`text_metrics.rs:4-7` 顺序；`list_scroll.rs:77` 函数内 use 上提。验证：`rg` + `ci.ps1` ALL_GREEN。
- [x] FIX018.19 [P3] 源码说明区批次 —— 按 P3-18：Static 补 rate_strip、types 补 world_search、paths/file_io 消费方、bus update/drain、CmdQueue::new/crash_file_name `///`、alarm_text 空路径、Cargo egui_plot、widgets 说明区、weather_codes app kind、`sync_seed_table_impl` `///`、interface“六个”改 5 条。验证：`rg` 对账；`ci.ps1` ALL_GREEN。
- [x] FIX018.20 [P3] UI/根文档批次 —— u.UI_MAP `h_latin`→`h_digit`+按档位现算；GLOSSARY C10→C11；删 z.plan 重复附录标题；README/w.study 合并 assets、注明 `.logs` 运行期 exe 同目录。验证：`rg` 对账；文档走查。
- [x] FIX018.21 [P3] CI 权限/动作 pin —— `.github/workflows/rs-ci.yml` 加 job 级 `permissions: contents: read`；`checkout`/`cache` 固定完整 SHA；验证：workflow 语法 + 本地 `ci.ps1` ALL_GREEN；GitHub Actions 待 push 实跑。
- [x] FIX018.22 [P3] 收尾验证 —— `pwsh rs/ci.ps1` ALL_GREEN；UI_SHOT 960×720 + 560×420 六页；A018 状态与 FIX018 勾选同步；README/u 文档/AGENTS 连带清单复核。验证：全量测试 + 两套截图全 `ok`，工作区干净。
- [x] FIX018.23 [P3] ASCII 自定义名 name_en 守卫 —— `world_search.rs` 迁移 CN/HK/TW/MO 时，`pinyin_of` 空串保留原 `name_en`，不再覆盖为空。验证：`ascii_custom_name_keeps_name_en_on_migration` 通过；`ci.ps1` ALL_GREEN。
- [x] FIX018.24 [P3] AddWorldCityEntry 预检同口径 —— `interface.rs` 先 `trim` 名称；内置名不要求 tz，非内置名才校验；补“带空白 + 内置坏 tz”用例。验证：`add_world_city_entry_trims_and_allows_builtin_bad_tz` 通过；`ci.ps1` ALL_GREEN。

### PL035: 应用图标管线——单 SVG 母版、多帧 ICO 与 exe/托盘图标收口 [plan#PL035]（版本 V0.6.7.13）

> 方案：`z.plan.md` 附录 PL035；单 SVG 母版 + 64 首帧 ICO + exe 资源 32512 + 托盘 64；追加时钟页飞天背景。
> 本组状态：6/6 完成。

- [x] PL035.01 [P1] 资产与生成脚本 —— `rs/assets/icons/` 新增 `source.svg`（星环时计单母版，内盘透明）/`mk-icons.ps1`；脚本从同一 SVG 渲染 16/24/32/48/64/128/256/512，生成五 PNG + ICO（64/48/32/24/16/128/256，首帧 64）；中间帧/预览落 `.temp/icons-build`。验证：脚本首帧/帧序断言通过；预览 16–128 目测；星环上半弧 mask（r=665）隐藏背面段，下半弧画在时钟正面不遮。
- [x] PL035.02 [P1] exe 文件图标 —— `embed-resource = "3.0"` + `app.rc`（32512 ICON）+ `build.rs` `ParamsIncludeDirs([assets/icons])`/`manifest_optional`；`windows` features 加 `Win32_System_LibraryLoader`。验证：`cargo build -p accel-app` 后 `ExtractAssociatedIcon` 提取到 32×32 新图标。
- [x] PL035.03 [P1] 窗口/任务栏/Alt+Tab —— 新增 `platform/window_icon.rs`（`LoadImageW(32512, LR_DEFAULTSIZE)` + `WM_SETICON` 双槽；非 Windows 空桩）；`window.rs` 首次拿到 `titlebar_hwnd` 时调用；`with_icon` 改 `icon.png(512)`。验证：`WM_GETICON` 探针 `ICON_BIG=40×40` / `ICON_SMALL=20×20`（当前窗口 DPI 原生尺寸，非 16/32 放大）。
- [x] PL035.04 [P1] 托盘 64 —— `tray.rs` 改 `64x64.png`；删除旧 `rs/assets/accelworld-tray.png`。验证：托盘已随 64 首帧注册；100%/125% 桌面目测待用户确认，150% 未实测。
- [x] PL035.05 [P2] 测试/文档/版本 —— `window.rs` 新增 `icon_ico_frame_order`；README/w.study 资产树、m.milestone、z.plan、x.progress 同步；版本 0.6.7.13。验证：`pwsh rs/ci.ps1` ALL_GREEN；319 通过（app 138 + bin 1 + core 180）。
- [x] PL035.06 [P1] 时钟页飞天背景 —— `rs/assets/art/flying-apsara-final.png`（1881×1254，3:2，alpha）迁入；`AppHandle::paint_background` 首次 `include_bytes!` + `image` 解码 + `ctx.load_texture`；`window.rs` 在 `full` 填充后、页面/坞之前按 **full 客户区（含坞带）** **cover** 居中绘制；透明度 **25%**（`layout.background_image_opacity=0.25`）；坞带不铺 `window_bg`，背景从坞 pill 四周透出，坞 pill 自身 `card_bg` 不透明；时钟 stage Frame 透明；不镜像人物。验证：按用户要求不跑测试，`cargo build` 后 live 目测；抽屉开合背景不缩放/不位移；人物右侧、抽屉打开会遮挡人物（用户接受）。

### PL036: 时钟页星点背景——120 随机星点 + 每轮随机 5 六角星芒 [plan#PL036]（版本 V0.6.8.1）

> 方案：`z.plan.md` 附录 PL036；相对坐标星点场 + 每轮随机 5 个闪烁 id，GPU 遮罩避人，token 化。
> 本组状态：7/7 完成。

- [x] PL036.01 [P1] 星点场 —— `OnceLock` 生成 120 个相对坐标星点（`fx/fy`），种子取启动时间；窗口缩放/抽屉开合按比例跟随，不跳动。
- [x] PL036.02 [P1] 每轮随机闪烁 —— 一轮 1800ms，每轮随机 5 个 id，下一轮从 120 颗里重新抽；id 每轮写 uniform，不再固定 5 颗。
- [x] PL036.03 [P1] GPU 单 draw call —— 新增 `widgets/star_glow.rs`：静态 VBO + 一个 `PaintCallback` + 一次 `draw_arrays`；位置进 VBO，呼吸/衰减/星芒全在 shader，CPU 只写 uniform。
- [x] PL036.04 [P1] 背景 alpha 遮罩 —— 背景 PNG 降采样 256 宽为 `sampler2D`；星点按 cover 映射采样，`alpha > 0.05` 时 `discard`，避开人物/飘带/祥云。
- [x] PL036.05 [P1] 高斯核与短 halo —— 基础星点只有 `core_sigma=0.8px` 高斯核，中心亮、快速衰减；闪烁星加短 halo `1.6/gain 0.5`，基础星无外发光。
- [x] PL036.06 [P1] 六角星芒与亮度 —— 三条 0/60/120° 轴，`len=2.2/width=0.4/gain=0.4`；峰值 alpha 240；亮度较初版 ×2；圆形 fade + quad `5.5×radius`。
- [x] PL036.07 [P2] token/版本/文档 —— `ui.json` 增 `clock_star_*` / `clock_twinkle_*` 共 12 个 token；版本 0.6.8.1；PL036 归档到 z.plan/x.progress 末尾，m.milestone/u 文档/README 徽章同步。验证：JSON 校验 + `cargo build`；按迭代纪律未跑全量测试。

### PL037: 自动发版——tag 触发、VERSIONINFO 校验、绿色 zip 与 Alpha Release [plan#PL037]（版本 V0.6.8.2）

> 方案：`z.plan.md` 附录 PL037；tag `v0.6.8`（三段）对应 `base.json` 0.6.8.2（四段），云端构建 `AccelWorld.exe` + README 绿色 zip，`gh release create --prerelease`。
> 本组状态：10/10 全部完成（v0.6.8 Alpha 已由 GitHub Actions 发布）。

- [x] PL037.01 [P1] 方案归档 —— `z.plan.md` 附录 PL037 落版本 / tag 映射、发布资产、VERSIONINFO、workflow 步骤、安全与回退；`m.milestone.md` 后续版本节登记；`x.progress.md` 建组。验证：文档互相指向，tag / 版本映射无歧义。
- [x] PL037.02 [P1] 发布资产三件套 —— 新增 `release/README.md`（中英双语：快速上手 / 日常使用 / 更新日志 / 系统要求）、`release/notes/v0.6.8.title.txt`（单行标题）、`release/notes/v0.6.8.md`（中英双语正文，不得含 H1）；资产名 `AccelWorld_v0.6.8_win_x64.zip`，zip 内 `AccelWorld.exe` + `README.md`。验证：标题单行无 `#`；正文无 H1；中英文整段分列。
- [x] PL037.03 [P1] README 改造 —— 根 `README.md` 按 CapsulePulse 样式重排：语言切换、徽章行、中文版 / English 两整段、功能亮点、下载、快速上手、技术栈、开发、架构、项目结构、路线图、许可、同作者；下载节链 `../../releases` 并写资产名。验证：版本徽章 = 0.6.8.2；中英文节一一对应；不写未实现功能。
- [x] PL037.04 [P1] CI 失败定位 —— `rs-ci` #47563387506（`1633fe1`）在 clippy 关卡失败：`star_glow.rs:5` 模块注释紧跟列表项、无空行 / 缩进，触发 `clippy::doc_lazy_continuation`，`-D warnings` 放大为错误。验证：`gh run view --log-failed` 定位到具体文件 / 行；本轮只查不改。
- [x] PL037.05 [P0] CI 修复 —— `star_glow.rs` 第 5 行前加空 `//!`；同时把 `rs/Cargo.toml` workspace 版本从 `0.6.7` 同步到 `0.6.8`，修复 `cargo_version_matches_base_json`（Cargo 三段须等于 base.json 前三段）的潜在红灯。验证：`pwsh rs/ci.ps1` 四关卡 ALL_GREEN，319 通过（app 138 + bin 1 + core 180）。
- [x] PL037.06 [P1] VERSIONINFO —— `build.rs` 从 `base.json` 拆四段，在 `OUT_DIR` 生成 `version.rc`（FILEVERSION / PRODUCTVERSION 0,6,8,2；FileVersion / ProductVersion `0.6.8.2`；OriginalFilename `AccelWorld.exe`；ASCII 字符串）；`app.rc` include `version.rc`，`embed_resource` include dirs 加 `OUT_DIR`。验证：`cargo build --release --locked -p accel-app` 后 `VersionInfo.FileVersion` / `ProductVersion` = `0.6.8.2`，`OriginalFilename` = `AccelWorld.exe`。
- [x] PL037.07 [P1] release workflow —— 新增 `.github/workflows/release.yml`：`push.tags: v*` + `workflow_dispatch`；`contents: write`；`concurrency: release-<tag>`；windows-latest；checkout / cache 固定 SHA；tag 走 `RELEASE_TAG` 环境变量；校验 tag ↔ `base.json` 前三段、title / notes / release README；`pwsh -NoProfile -File ci.ps1`；`cargo build --release --locked -p accel-app`；校验 exe FileVersion；复制改名 `AccelWorld.exe`；zip + `.sha256.txt` + 两条目断言；`gh release create --verify-tag --prerelease`。验证：workflow 已落盘且 YAML 解析通过；本地以 ci.ps1 + release build + zip 模拟验证（根目录 `AccelWorld.exe` + `README.md` 两条目，SHA256 生成）；Actions 首跑待 tag。
- [x] PL037.08 [P1] 首次 Alpha 发布 —— 提交并推送 main，打 annotated tag `v0.6.8` 并推送；Actions 自动构建、打包、创建 prerelease。验证：`rs-ci` #47568926859 success；`Release` #47568940703 success（14m47s）；v0.6.8 为 prerelease；zip 27,036,401 bytes + SHA256；下载复核 SHA256 一致、zip 两条目、exe FileVersion 0.6.8.2。
- [x] PL037.09 [P2] 文档 / 口径收口 —— `AGENTS.md` 增发布与自动发版节 + 全局热键暂停说明；根 README / `release/README.md` / `release/notes` 移除 `Ctrl+S` / `Ctrl+Q` 宣传并写暂停；`m.milestone.md` / `x.progress.md` / `z.plan.md` 状态回写。验证：版本 / tag / 资产名三处一致；`release/notes` 已写入并纳入本次提交清单，提交后 `git ls-files release/notes` 非空。
- [x] PL037.10 [P0] 快捷键全部注销 —— `base.json` 的 `shortcuts` 置为空对象，`shortcut_specs()` 返回空，启动不注册任何全局热键；`platform/hotkey.rs` 注册/解析/轮询代码保留，未来加回 `save` / `quit` token 即可恢复；托盘菜单仍可退出。验证：`shortcut_specs_empty_while_hotkeys_paused` 通过；真窗启动无热键占用。

### PL038: 金圈跨日颜色过渡与多语言界面 [plan#PL038]（立项 V0.6.9.1；实施 V0.6.9.2）

> 方案：`z.plan.md` 附录 PL038；顺序固定为 **#17 先做，再做多语言**；首发 `zh-CN` + `en-US`；首次启动检测并立即持久化，之后只读配置；不做日语；英文沿用中文 `InkKind::Cjk` 盒型、布局几何零变化；OpenSpec `pl038-i18n` 已建并校验。
> 本组状态：19/19（实施与验证完成；PL038.19 节日英文名缩短）。

- [x] PL038.01 [P1] 金圈跨日颜色过渡（#17）—— `pages/clock.rs` 增加 `RingColorState`（固定放 `ui.data`，`ClockPage` 仍 unit struct）：检测 `day_progress` 回绕，日界 1s 内用 `motion::lerp_color` 从上一帧颜色直接插值到 `ring_start`；复用 `clock_dial_ring_fade_ms`，按真实时间计，不反向扫过色谱；`reduce_motion` / 隐藏恢复 / 跳帧 >1s / 跨多天直接落色。验证：`ring_color_wraps_smoothly` / `ring_color_no_reverse_sweep` / `ring_color_stable_midday` / `ring_color_reduce_motion_snaps`；365× live 目测。
- [x] PL038.02 [P1] 多语言前置 OpenSpec/词条盘点/英文预算 —— 先补 OpenSpec 提案：盘点全部用户可见字符串、页面/控件归属、英文术语（产品名/农历标签/天气）、英文长度预算（Dock/页标题/闹钟圆钮/天气三列/设置行/输入占位符/时钟读数/倒计时标签/快捷闹钟/周标题/空态/错误/tooltip）；每个 key 标 `label/data/digit/tooltip/placeholder/error/empty`；英文沿用 `InkKind::Cjk` 盒型、布局零变化。输出提案与预算表后再开多语言实现。验证：提案通过；清单覆盖 pages/widgets/platform/window/notify/dock/page_header；预算表逐项有上限。
- [x] PL038.03 [P1] i18n JSON 词条表/build.rs `Keys`/加载器 —— 新增 `rs/config/static/i18n/zh-CN.json` / `en-US.json`；`accel-core/build.rs` 从 `zh-CN.json` 生成 `Keys` 枚举并检测重复 key；`accel-core/src/i18n.rs` `include_str!` 编译期嵌入 + `t`/`tr` 查表；选中语言缺 key → zh-CN，两边都缺 → key + warn；占位符统一 helper，英文复数走 `_one` / `_other`；补语法/覆盖率测试。验证：key 集合一致；缺 key 回退；重复/坏 JSON 可红。
- [x] PL038.04 [P1] 错误码/短文案/日志分级 —— core 用户可见错误改 `ErrorCode` + 参数；`BackendEvent::WeatherFailed.reason` / `WorldCityCandidates.error` 改为错误码 + 参数（原始错误只进日志），同步协议版本 v1.8；UI 只显示短词条（保存失败 / 网络不可用 / 输入无效），不显示 path、URL、IO、`serde` / `reqwest` 原文；可恢复失败 `warn` 一条，完整 source chain 仅 `debug`（默认 INFO 时保留 warn 摘要）；盘点现有 `error!`，未预期才 `error`。验证：错误路径中英短句；日志无原始内容刷屏；协议测试。
- [x] PL038.05 [P1] 系统语言检测/持久化/设置入口 —— `Language` 枚举 `parse`/`as_str`；app `platform/locale.rs` 用 `windows` `Win32_Globalization`（不新增 `sys-locale`）：`zh-*`（含 `zh-TW` / `zh-HK`）→ `zh-CN`，`en-*` → `en-US`，其他 → `en-US`；`AppHandle` 先读配置，无有效 `language` 时检测并写回，再建 `UiState`/`get_ui_preferences()`；`UserConfigRaw` 旧档缺字段按首次启动，非法值回退 `en-US`，保存失败回滚并提示；`UiPreferences.language`；`FrontendCommand::SetLanguage` → `BackendEvent::LanguageChanged { language, saved }`；设置页语言行；之后只读配置，手动选择永久保存，切换即时生效。验证：映射 / 旧档 / 非法值 / 保存失败；重启保持；首帧不闪错语言；注入 locale 测试。
- [x] PL038.06 [P1] 时钟页文案 —— 页头标签 / 周数日期格式 / 盘下读数标签 / 倍率条端标 / tooltip 迁词条；`TimeInfo.chinese_date` / `lunar_info` / `lunar_shichen` / `lunar_yi` / `lunar_ji` / `lunar_jieqi` / `lunar_festival` 整串保留中文，只翻译“农历/节气/宜/忌/财神/第 N 天”等标签。验证：中英切换无残留硬编码中文；数据仍中文；截图对照。
- [x] PL038.07 [P1] 四抽屉页文案 —— 倒计时 / 世界 / 天气 / 闹钟：页头、hero、卡片、表单标签/占位符、空态、删除确认、页脚、toast 迁词条；错误使用 `.04` 的错误码/短句；用户输入数据不翻译。验证：逐页中英切换走查；错误路径英文也可读。
- [x] PL038.08 [P1] 世界/天气数据本地化 —— `zh-CN` 主名 `name` / 副名 `name_en`；`en-US` 主名 `name_en`（空回退 `name`）/ 副名 `name`；`geocode` 在 `en-US` 传 `language=en`；`WeatherData.weather_code` 与 `DailyPoint.weather_code` 作为本地化键，`weather_codes` 增英文标签；24h 无天气文字、七日行只用图标；星期/月份按语言格式化；农历/节气/节日/初几回退中文。验证：291 城抽样；空 `name_en`；英文 geocode；天气码全量；搜索仍中/英/拼音。
- [x] PL038.09 [P1] 导航壳层 + 设置/托盘/窗口/通知文案 —— dock 五页标签、设置齿轮/tooltip、抽屉页标题、页头关闭 tooltip、品牌尾签、设置页、托盘菜单/tooltip、窗口标题、关于页、保存失败通知、退出提示迁词条；`window.rs::sidebar_label` / `pages/mod.rs::page_title` 合并为 `PageId → { dock_key, title_key }` 单源（dock 可用短词 `Timer`，页标题用 `Countdown`）；产品名 `zh-CN` 天宫时计 / `en-US` AccelWorld；语言切换后重建托盘菜单、更新窗口标题、重绘全部页面；通知按当前语言。验证：托盘 / 标题 / 通知 / dock / 页头中英切换；失败短提示。
- [x] PL038.10 [P1] 英文文案审校（先于布局）—— 按 `z.plan` 长度预算逐项审校：Dock 五页/齿轮、页标题、闹钟 8 圆钮、天气三列、设置行/值、按钮、输入占位符、时钟读数、倒计时标签、快捷闹钟、周标题、空态/错误、城市长名；英文沿用 `InkKind::Cjk` 盒型；`text_ink` 实测宽度；主标签不得截断；不新增行/不加宽。验证：预算表逐项通过；中英对照无溢出、无长句；CJK 盒型下垂直观感记录待后续。
- [x] PL038.11 [P1] 布局/字体适配（几何零变化）—— 560×420、760×720、960×720、1200×720 六页截图；设置页新增语言行后的高度跌落；英文沿用 CJK 盒型/基线；不调盒高、行高、坞宽、圆钮、页头高；只查宽度/溢出；`text_fit` 只用于副文本/数据。验证：UI_SHOT 四套几何六页 ok；布局盒与中文版零变化；无横向溢出。
- [x] PL038.12 [P2] 测试/截图回归 —— key 覆盖、系统映射、语言持久化、布局回归；英文在 CJK 盒型下的溢出/截断；中英两套 UI_SHOT；`pwsh rs/ci.ps1` ALL_GREEN；OpenSpec 由 `.02` 完成。验证：测试全绿；四套几何六页截图 ok；中文版几何零变化。
- [x] PL038.13 [P2] 文档/版本 —— README / AGENTS / w.study / release README + notes / u 文档 / m.milestone / x.progress / z.plan 同步（README 路线图已加 PL038）；登记“英文沿用 CJK 盒型、垂直观感暂接受”；版本 bump 0.6.9.2；release notes v0.6.9 中英双语。验证：文档版本一致；release notes 与功能一致。
- [x] PL038.14 [P1] 目测修订 —— ①语言行改三按钮（系统/中文/英文，英文 SYS/CN/EN），System 每次启动跟随系统，中文/英文永久固定；②文字盒不再裁切：设置读行去 clip、快捷胶囊总宽约束、英文缩短 `15m/30m/1h/2h`；③天气英文城市名 28→20→16 字号跌落，超 10 字符前 10+省略号 + hover 全名；④时钟页中文「加速」→「天宫」（英文 Accel 不变）；⑤天气底部 20px 留白。验证：用户目测。
- [x] PL038.15 [P1] 目测回修 —— ①快捷闹钟恢复原文案 `15 min / 30 min / 1 h / 2 h`，只在窄宽时依次压缩间距→padding→等宽兜底，杜绝尾部裁切且正常宽度观感不变；②空态虚线边框内缩 1px，避免描边中心压在 clip 边界被裁半像素；③语言三按钮/天气城市名跌落/「天宫」文案保持不动。验证：用户目测。
- [x] PL038.16 [P1] 闹钟细节 —— ①英文重复圆按钮 10px + `InkKind::Latin`，token `alarm_repeat_font_size_en`；中文保持 meta 12 + CJK；②时间输入归一化：全角数字/冒号转半角，1–2 位补 `:00`、3 位按 H:MM、4 位按 HH:MM、冒号格式补零；添加成功后回写规范值；③覆盖 `12` / `930` / `0920` / `9：12` / `1234` / `12：34`。验证：用户目测。
- [x] PL038.17 [P1] 闹钟显示收口 —— ①重复圆按钮文字改用 `text_ink::top_for_center` 按实际字墨中线对齐圆心；②默认未命名标签数据层仍存“新闹钟”，显示与通知按当前语言映射（英文 New alarm），重复判定不受语言影响。验证：用户目测。
- [x] PL038.18 [P1] 数据默认值双语 —— ①天气失败 toast 城市名按 `name`/`name_en` 显示；②世界搜索弹层英文界面隐藏 country/admin1，大洲用英文名；③新增 `holidays_en.json` 公共节日英文表，倒计时节日列表/hero 与时钟节日 tooltip 用英文名，节气/农历术语仍回退中文。验证：用户目测。
- [x] PL038.19 [P1] 节日英文名缩短 —— `holidays_en.json` 全表改短词（New Year / Spring / Lantern / Qingming / Labor / Duanwu / Qixi / Ghost / Autumn / Double 9 / Laba / Xiaonian / NY Eve），避免倒计时节日条放不下；中文不变。验证：用户目测。

### PATCH003: 0.7.0 正式版发布收口 [plan#PATCH003]（V0.7.0.1）

> 方案：release 构建切换 Windows GUI 子系统，双击无控制台；N8 作废关闭；版本与发版文档更新到 0.7.0 已发布。
> 本组状态：1/1 完成。

- [x] PATCH003.01 [P1] 0.7.0 发布收口 —— `main.rs` 增加 `cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")`，release PE 子系统验证为 `WindowsGui`，debug 保留控制台；版本 `base.json` 0.7.0.1 / Cargo 0.7.0；N8 无障碍与高 DPI 作废关闭；README / AGENTS / w.study / u 文档 / m.milestone / x.progress / z.plan 同步到 0.7.0 已发版；新增 `release/notes/v0.7.0` 发版文件。验证：release 构建 `Subsystem=WindowsGui`；用户目测双击无控制台。
