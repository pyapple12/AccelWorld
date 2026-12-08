# AccelWorld 重构方案与进度（z.plan.md）

> 依据：2026-08-08 项目审计（对照 AGENTS.md 规范，参考 DeepTransHub 分层结构）
> 状态：**Rust 版 0.7.0 正式版已发布；当前 0.7.0.1 为发布收口版**——Python 时代 S1-S10（ver 0.46）与 UI 2.0/3.0（0.5.x–0.6.0.0）已归档；Rust 重构 PL011–PL017 已完成（core 全量 parity + egui 外壳 + 五页 + 系统集成 + UI 精修 + UI 结构重排），PL018 已实施（退出自愈/落点校准/首帧门控/N9 裁决），PL019 已收口（图标/自适应/反馈动效），PL020–PL023 已实施，**PL024 已实施（表盘 320 母版等比 + 窗口尺寸 + GLOW/INK 探针）**，**PL025 已实施（天气直连/系统代理双通道 + 10 分钟自动重试）**，**PL026 已实施（数字族 Barlow Medium 内嵌平替）**，**PL027 已实施（天气代理开关/地址 + 冷启动缓存首屏）**，**PL028 已实施（世界时钟 hero/共享滚动/291 城 SQLite/搜索弹层）**，**PL029 已实施（天气城市跟随世界 hero/三列首块/30 分钟自动刷新）**，**PL030 已实施（天气双通道并发/快速重试阶梯/失败文案）**，**PL031 已实施（天气页高度跌落）**，**PL032 已实施（设置页减法/去滚动/开关/块盒子化/抽屉正文统一裁剪/天气错误行退役）**，**PL033 已实施（闹钟页对齐倒计时 + 一次性快速闹钟接线）**，**PL034 已实施（闹钟卡两行盒子化 + 重复圆按钮 + 启动/睡眠补提醒）**，**FIX013.01–38 审计修复收口**，**PATCH001 已实施（前后端职责收口）**，**PATCH002 已实施（时钟/世界/天气/设置/闹钟盒型收口 + 滚动条/矮高度跌落 + toast 形式收口）**，**PL035 已实施（应用图标管线 + 托盘/文件图标收口）**，**PL036 已实施（120 随机星点 + 每轮 5 六角星芒）**，**PL037 已实施并发布 v0.6.8 Alpha（tag 触发自动发版 + VERSIONINFO + 绿色 zip）**，**PL038 已实施（#17 金圈跨日 + 中英双语界面）**，当前版本 **V0.7.0.1**；A017 第 17 轮审计已归档，FIX017 已收口（14 修复 + 9 条件豁免）；A018 第 18 轮审计已归档，FIX018 已收口（20 修复 + 2 条件 + 1 永久）
> 历史 UI 审核报告已于 2026-10-29 移除，原文见 git 历史；下文相关引用按历史记录理解。
> 更新（2026-09-10）：接入 DeepTransHub 工作流体系；本文件新增「审计观察项豁免定案清单」与「附录（审计报告归档区）」。Python 时代内容已于 2026-12-06 精简为摘要，明细见 git 历史
> 更新（2026-10-16）：新增「Rust 重构总纲：AccelWorld RS」节（见下文），Python 版全量归档 `.archived/`
> 进度明细见 `x.progress.md`，本文件保留现役执行要点、审计归档与当前方案；Python 时代明细见 git 历史

---

## Python 时代（S1–S10，已归档）

- 2026-08 至 2026-10：Python（PyQt6 + Fluent Widgets）版完成 S1–S10 重构与三轮审计，版本推进至 `ver 0.46`；随后 UI 2.0/3.0 演进至 `0.6.0.0` 定版。
- 关键成果：五层包结构、`TimeInfo` / `LunarInfo` / `WeatherData` / `UserConfig` 数据模型、面板化 GUI 与独立托盘、后台天气 / 闹钟、静态配置层（`base.json` / `ui.json`）、pytest 单测与三轮审计收口。
- Python 版全量归档 `.archived/`（git 忽略，仅供 golden 夹具再生）；详细方案与逐项修复见 git 提交历史，本文不再留档。
- 当前现役为 Rust（egui + eframe/glow）重构版；Python 时代仅作背景说明。

---

## 审计观察项豁免定案清单（2026-09-10 随工作流体系接入初始化；2026-09-13 A001-A004 四轮观察项归拢定案；2026-10-18 补录 A005 七条；2026-10-18 再补录 A006 十八条＝15 永久 + 3 条件；2026-10-18 再补录 A007 九条＝8 永久 + 1 条件；2026-10-23 补录 A008 十四条＝14 永久，同轮清理指向已删文件的陈旧条目；2026-10-24 补录 A009 一条＝1 永久；A010 轮观察项 12 条经复核全部维持观察级、无新增豁免；A013 轮观察项 29 条经复核全部维持观察级、D 类残余 2 条增补永久豁免；2026-11-23 A013 修复轮补录 9 条＝5 永久 + 4 条件；2026-12-03 PATCH002 补录 4 条永久＝倒计时/闹钟 4:6、闹钟 7:3、天气三列均分）

> 豁免唯一权威源：已定案项审计时不再重复报告。新定案条目由归档环节（`.agents/skills/audit-report`）经用户确认后追加。
> 分级规则：①**永久豁免**——设计定案/用户保证/容错体系覆盖，后续轮次不再报告不再讨论；②**条件豁免**——当前条件下不可达或可接受，**触发条件变化时重新评估**（每项标注触发条件）。
> 归拢说明（2026-09-13）：A001-A004 四轮报告的参考级观察项已全部归拢至本清单（多轮重复项去重 + 单轮项逐一裁决），各报告观察项节已删除；3 条真缺陷当场热修复（chips 非法日期防护/from_index 越界回退/滑杆 int(round)，见各文件注释"热修复 2026-09-13"）；2 条已被后续修复自然消解（占位符格式、悬浮 rail 高度与 GL tint 硬编码）；chinese-calendar 数据年末维护项登记于 y.problems#8。
> 归拢说明（2026-10-18，A005 / Rust 侧首轮）：参考级观察项 13 条经用户复核——**6 条提升为 P3** 并入 FIX005（隐藏期事件时延 / 退出保存 / 边界 panic / auto 主题 GL / file_io 注释 / hourly 取数），余 **7 条**永久豁免（下表 2026-10-18 行）；Python 时代条目（A001-A004）保留原样，其对象代码已全量归档 `.archived/`（本轮不审计归档代码）。
> 归拢说明（2026-10-18，A006 / Rust 侧第 2 轮）：参考级观察项 22 条经用户复核——**4 条提升为 P3** 并入 FIX006（夹具计数断言 / clock 除零理论缺口 / 非 Windows 构建告警与桩缺对等导出 / lunar_compare 冗余列），余 **18 条**定案（下表 2026-10-18 A006 行：15 永久 + 3 条件）；A005 与本轮均已闭环的 Python 时代条目保留原样不复核。
> 归拢说明（2026-10-18，A007 / Rust 侧第 3 轮）：参考级观察项 11 条经用户复核——**2 条提升为 P3** 并入 FIX007（日志与配置路径基准不一致 / weather_code 非标量宽松容错），余 **9 条**定案（下表 2026-10-18 A007 行：8 永久 + 1 条件＝file_io 符号链接 TOCTOU）；「任何非 ASCII 上下文」类历史条目与已闭环项不复核。
> 归拢说明（2026-10-23，A008 / Rust 侧第 4 轮）：参考级观察项 18 条经用户复核——**2 条提升为 P3** 并入 FIX008（bus.rs Tick 回退字面量改读 token／Cargo.toml 版本注释同步），**2 条由归档动作即时消解**（z.plan 补 UIR 衔接纪要／本清单清理指向已删文件的陈旧条目：nav.rs/glass 族/render_probe/acrylic/ring 及 A005-A006 重叠行），余 **14 条**定案（下表 2026-10-23 行：全部永久）；UIR 重塑后部分旧行号漂移，同源条目按性质适用、行号以现行代码为准。
> 归拢说明（2026-10-24，A009 / Rust 侧第 5 轮）：参考级观察项 13 条经用户复核**全部维持观察级**（回落理由成立：无累计误差/既有定案/毫秒竞窗/静态常量可达性等）；另将「ThemePref 三态契约悬空＝仅存档定案的协议位保留」登记入永久豁免表（下表 2026-10-24 行），防止后续轮次误报。
> 归拢说明（2026-10-24，A010 / Rust 侧第 6 轮）：参考级观察项 12 条经用户复核**全部维持观察级**（回落理由成立：防御域常量/静态表 μs 级查表/两条件叠加才可达/token 可信等）；无提升、无新增豁免。ReplaceAlarm 零生产者已立 P3（FIX010 #7）不重复计；AGENTS 连带清单条目放宽已并入 FIX010 #3 随修复落地。
> 归拢说明（2026-11-22，A013 / Rust 侧第 9 轮）：参考级观察项 29 条经用户复核**全部维持观察级**；FIX013.01–17 已修复。其中 05/06 按“程序从未发布”定案——旧倒计时格式整体删除、旧天气缓存不做升级兼容；10/13 只做最低成本防御，完整退出状态机与热键测试外部占用残余登记永久豁免（下表 2026-11-22 两行），后续轮次不再报告。

### ① 永久豁免（不再讨论）

| 文件:行号                                             | 描述                                                                                | 定案理由                                                                                                        | 定案日期   |
| ----------------------------------------------------- | ----------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ---------- |
| modules/alarm_service.py:193-196                      | 闹钟触发去重键 \_last_triggered 仅内存不持久化（同分钟内重启理论可重复响一次）      | 单实例桌面应用；去重键含日期维度，触发窗口极窄（仅"精确触发分钟内重启"）；代码注释已声明接受（FIX001.21 P3#15） | 2026-09-11 |
| utils/monitor.py                                      | crash 日志文件名取启动日，跨天运行归档日期有差                                      | 纯日志归属，无可达危害（四轮复核零变化）                                                                        | 2026-09-13 |
| modules/weather_service.py                            | DNS rebinding TOCTOU                                                                | 固定官方域名，代码注释显式声明接受（四轮复核零变化）                                                            | 2026-09-13 |
| modules/weather_service.py:32                         | \_weather_cache 无锁                                                                | GIL 下原子，最坏重复请求一次（三轮复核零变化）                                                                  | 2026-09-13 |
| modules/chinese_calendar.py                           | lunar-python 异常直接上抛不包装                                                     | 符合窄捕获上抛策略，上层有单轮兜底（三轮复核零变化）                                                            | 2026-09-13 |
| modules/alarm_service.py                              | enabled 双重检查                                                                    | 无害冗余防御（四轮复核零变化）                                                                                  | 2026-09-13 |
| utils/monitor.py                                      | 重复 install_crash_handler 窗口期旧 fd 失效                                         | main.py 单点装配，无可达触发路径                                                                                | 2026-09-13 |
| utils/monitor.py:71-74                                | Qt 消息回调 \_handler 无 try/except                                                 | 回调体仅安全属性访问 + logger.log（logging 内部自吞异常）                                                       | 2026-09-13 |
| utils/monitor.py:11-12                                | utils 层 import PyQt6（与分层先例有张力）                                           | 代码有注释论证，无运行时影响（三轮复核零变化）                                                                  | 2026-09-13 |
| modules/weather_service.py                            | 重定向被拒后按网络错误重试（约 2s 浪费）                                            | 官方接口正常不重定向（三轮复核零变化）                                                                          | 2026-09-13 |
| utils/file_utils.py                                   | 临时目录整目录放行超出最小写入面                                                    | 有注释依据（pytest 隔离豁免，三轮复核零变化）                                                                   | 2026-09-13 |
| ui/panels/clock_panel.py                              | QPropertyAnimation 每 tick stop/start                                               | T004.3 既有设计取向，单线程无竞态收敛正确（四轮复核零变化）                                                     | 2026-09-13 |
| ui/glass_card.py                                      | 卡片 resize 全量重渲染纹理                                                          | T005 定案取向，缩放非高频（三轮复核零变化）                                                                     | 2026-09-13 |
| ui/glass_card.py                                      | \_posToValue 值映射域与视觉行程域 2px 偏差                                          | 绘制几何细节，用户定案视觉优先（三轮复核零变化）                                                                | 2026-09-13 |
| ui/main_window.py                                     | 窗口隐藏托盘后快捷键失效                                                            | Qt WindowShortcut 机制固有，托盘菜单有等效入口（三轮复核零变化）                                                | 2026-09-13 |
| main.py                                               | 未设 QApplication.applicationName                                                   | 外观类（四轮复核零变化）                                                                                        | 2026-09-13 |
| utils/logger.py                                       | 重开失败期每次 emit 重试的开销                                                      | 注释声明"自动重试直至恢复"设计取向；INFO 低频（三轮复核零变化）                                                 | 2026-09-13 |
| utils/file_utils.py                                   | 原子写无 fsync，掉电丢最近一次保存                                                  | 桌面应用可接受（三轮复核零变化）                                                                                | 2026-09-13 |
| modules/alarm_service.py                              | replace_alarm 不清理同 id 去重键                                                    | 编辑保留原 id，去重键仍有效，本就无需清理（2026-09-13 调查定案）                                                | 2026-09-13 |
| ui/audio_player.py                                    | QMediaPlayer/QAudioOutput 引用滞留与 GC 疑虑                                        | A002 探针证伪（C++ 侧持引用），记录防复发                                                                       | 2026-09-13 |
| ui/panels/alarm_panel.py                              | refresh_list 在信号栈内 clear+重建                                                  | FIX004.1 后清空前显式注销场景面，较原行为更安全；Qt 延迟删除实践安全                                            | 2026-09-13 |
| modules/chinese_calendar.py                           | 干支按立春分界                                                                      | 库默认口径，民俗流派选择（两轮复核零变化）                                                                      | 2026-09-13 |
| modules/alarm_service.py                              | 哔声 duration=200 硬编码                                                            | 单次使用常量，有注释依据（两轮复核零变化）                                                                      | 2026-09-13 |
| 各级 \_\_init\_\_.py                                  | 空文件无说明区                                                                      | 空包标记，历轮未列                                                                                              | 2026-09-13 |
| ui/gl/glass_canvas.py:53-55                           | 场景脏轮询 QTimer 启动后无 stop（隐藏期空转）                                       | 空闲期仅布尔比较，开销可忽略                                                                                    | 2026-09-13 |
| ui/gl/glass_canvas.py:134                             | monotonic % 3600 每小时呼吸相位跳变一次                                             | hover 呼吸可见性极低                                                                                            | 2026-09-13 |
| ui/gl/shaders.py                                      | 材质微调常量（云雾/rim/bezel/spec/投影/色散错位/veil/alpha 档）                     | GLSL 材质参数，有注释依据，非业务配色                                                                           | 2026-09-13 |
| accel-core/src/alarm.rs:188                           | Rust：obj["sound_type"].as_str().unwrap()                                           | 前置匹配已保证该键为字符串（可证明安全），仅风格问题                                                            | 2026-10-18 |
| rs/fixtures/manifest.json:12、z.plan.md 工程树/字段名 | Rust：manifest generated_by 与计划文本路径/字段名漂移                               | 属历史方案 spec 与已登记执行偏移（z.plan.md:899、910）                                                          | 2026-10-18 |
| accel-core/tests/parity.rs 静态计数 155               | Rust：与 m.milestone 快照计数 145（PL014 时点）不冲突                               | 时点快照口径差异，非缺陷                                                                                        | 2026-10-18 |
| rs/Cargo.lock 多版本传递依赖                          | Rust：chrono-tz 0.8.6/0.10.4、thiserror 1/2、windows 0.61/0.62 并存                 | 直接依赖版本单一、清单一致，属第三方传递依赖                                                                    | 2026-10-18 |
| accel-core/src/alarm.rs:63-71,170                     | Rust：PRESET_SOUND_CONFIG 枚举参数表；obj["sound_type"].as_str().unwrap()           | 有注释依据的固定枚举表；前置 match 已保证该键为字符串（可证明安全）                                             | 2026-10-18 |
| accel-core/src/interface.rs:24                        | Rust：BUS_CAPACITY=64 通道容量                                                      | 单次使用无调参场景常量（满载对策已由 FIX005.22 落地）                                                           | 2026-10-18 |
| accel-core/src/weather.rs:307-308                     | Rust：LAT_RANGE/LON_RANGE 地理定义域常量                                            | 地理常量、有注释依据（SSRF 校验用）                                                                             | 2026-10-18 |
| accel-core/src/data/world_cities.rs:18                | Rust：world_cities.json 置 config/static/ 而其余表在 rs/data/                       | 说明区已登记 z.plan 执行偏移，非缺陷                                                                            | 2026-10-18 |
| accel-core/src/settings.rs:216、alarm.rs:212          | Rust：to_json_value 用 .expect("不可能失败")                                        | 全字段 serde 可序列化，不可达                                                                                   | 2026-10-18 |
| accel-app/src/platform/notify.rs:5、tray.rs 菜单文案  | Rust：AUMID ／ 中文菜单文案（DWMSBT_TRANSIENTWINDOW／acrylic.rs 引用已随 UIR 删除） | 平台常量与 UI 文案，单次使用无调参场景                                                                          | 2026-10-18 |
| accel-app/src/pages/ime_sim.rs                        | Rust：整文件 #![cfg(test)]                                                          | 设计定案（真机 IME 实测取消）                                                                                   | 2026-10-18 |
| accel-app/src/window.rs:692-696                       | Rust：字体搜索目录固定 C:/Windows/Fonts 等                                          | 平台集成路径常量（族名已 token 化）                                                                             | 2026-10-18 |
| accel-app/src/theme.rs:211,238,277                    | Rust：accent/tint 键损坏兜底色值                                                    | 纯防御路径，键齐备时不可达                                                                                      | 2026-10-18 |
| accel-core/src/alarm.rs:560-570                       | Rust：quick_target 注入 now 而落库 created_at 取真实钟                              | 生产路径两者同源，仅测试语义缝隙                                                                                | 2026-10-18 |
| y.problems.md:18-19、z.plan.md:830,910                | Rust：y.problems 行内自引用；总纲修订二仍列 egui_extras                             | 表述瑕疵与历史定案 spec（漂移已登记，A005 已豁免同源）                                                          | 2026-10-18 |

| 文件:行号                                                                                                                                         | 描述                                                                                                                                        | 定案理由                                                                                                                                                                                        | 定案日期   |
| ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- |
| accel-app 各 UI 文件（window/pages/widgets/theme）                                                                                                | Rust：派生局部几何/间距字面量（含设置浮窗锚点；nav/ring 等已删文件引用随之失效，UIR 新 UI 同源适用）                                        | 绘制几何细节参数，无调参诉求（A005-A008 同源延续；应 token 化项已落地）                                                                                                                         | 2026-10-18 |
| accel-core/src/audio.rs:20-31,52,59-60                                                                                                            | Rust：amplify(0.2)／静音段 44.1kHz 单声道／懒初始化持锁探测设备                                                                             | 有注释依据的音频参数；单次点火无可达性能危害                                                                                                                                                    | 2026-10-18 |
| accel-core/src/weather.rs:338-339、alarm.rs:563-571、accel-app/src/pages/countdown.rs:55                                                          | Rust：固定 API base（SSRF 防线组成部分）／quick_target 中文标签／24h 校验常量                                                               | 构造期固定 base 有注释依据；UI 文案与 UX 规则无调参诉求                                                                                                                                         | 2026-10-18 |
| w.study.md:46、y.problems.md:18-19,21-24、z.plan.md:948,1028                                                                                      | Rust：三表表述瑕疵／行内自引用／总纲仍列 egui_extras                                                                                        | 表述瑕疵 + 历史 spec 漂移（A005 已豁免）                                                                                                                                                        | 2026-10-18 |
| accel-core/src/alarm.rs:395-399                                                                                                                   | Rust：gen_id 8 位十六进制域的跨进程/跨重启理论碰撞（计数器随进程重置）                                                                      | uuid4[:8] 形态 parity 硬约束＋概率极低＋说明区已登记语义                                                                                                                                        | 2026-10-23 |
| accel-core/src/alarm.rs:118,139-147                                                                                                               | Rust：Alarm/AlarmDraft 的 serde derive 未使用（序列化走 to_json_value）                                                                     | 总线为进程内枚举，零成本 API 面，删除收益趋零                                                                                                                                                   | 2026-10-23 |
| accel-core/src/interface.rs:21、alarm.rs:580、settings.rs:199、chinese_calendar.rs:212                                                            | Rust：THEME_CHOICES／「快捷 N 分钟」／「我的目标」迁移文案／365 天 chips 窗口                                                               | UI 文案与有注释算法参数，非「配置承诺存在而未进」形态                                                                                                                                           | 2026-10-23 |
| accel-core/src/interface.rs:399-412                                                                                                               | Rust：闹钟一次性自动禁用仅内存，延迟到下次保存落盘                                                                                          | 装载期 is_expired_at 自愈禁用，终点状态一致                                                                                                                                                     | 2026-10-23 |
| accel-core/src/weather.rs:150-158                                                                                                                 | Rust：错型元素复用 SeriesMissing 变体                                                                                                       | 仅诊断文案归类不精确                                                                                                                                                                            | 2026-10-23 |
| accel-app/src/window.rs:353,614,236,385、bus.rs:207                                                                                               | Rust：托盘 1s 节流／退出存档 300ms／平台轮询 200ms／PENDING_CAP=256／探针 1200ms                                                            | 工程节奏常量，单点使用，无调参场景                                                                                                                                                              | 2026-10-23 |
| accel-app/src/window.rs:79-93                                                                                                                     | Rust：每帧 DWM 属性写入                                                                                                                     | 幂等且受 repaint 节流约束                                                                                                                                                                       | 2026-10-23 |
| accel-app/src/window.rs:926                                                                                                                       | Rust：字体兜底表含 msyhbd.ttc（粗体）                                                                                                       | 极罕见命中（常规 msyh 缺失才轮到），留观察                                                                                                                                                      | 2026-10-23 |
| accel-app/src/pages/alarm.rs:48,116 ↔ theme.rs:38                                                                                                 | Rust：faint_bg 兜底灰 10 与 38 两处不同                                                                                                     | 键恒存在兜底不可达                                                                                                                                                                              | 2026-10-23 |
| accel-app/src/widgets/digits.rs                                                                                                                   | Rust：cell_width 每帧多次 layout "0"（hero 一帧 4 次）                                                                                      | 单字符量宽开销极小                                                                                                                                                                              | 2026-10-23 |
| rs/crates/accel-app/src/bin/                                                                                                                      | Rust：空目录本地残留                                                                                                                        | git 不跟踪空目录，clone 者不可见，工作区卫生                                                                                                                                                    | 2026-10-23 |
| y.problems.md:55、x.progress/milestone 历史注记                                                                                                   | 玻璃/render_probe 历史表述                                                                                                                  | 历史执行记录当时真实，历史豁免                                                                                                                                                                  | 2026-10-23 |
| types.rs:153、interface.rs:21、settings.rs theme 字段、base.json default_theme                                                                    | Rust：ThemePref 三态契约悬空（app 仅深色零消费）——「仅存档定案」的协议位保留，SetTheme 命令位不动                                           | FIX008.2 完成注记明示的有意保留；退役须连带 parity 域，另立产品决策                                                                                                                             | 2026-10-24 |
| accel-app/src/window.rs:435-503；platform/hotkey.rs:58-92                                                                                         | Rust：退出/关闭完整状态机残余（托盘创建成功但菜单失效、多通道同时退化、Close 重发竞窗等组合）                                               | FIX013.10 已落最低成本防御：CancelClose、无托盘一律保存退出、has_quit 能力探针；残余组合不再承诺完整枚举，永久豁免                                                                              | 2026-11-22 |
| accel-app/src/platform/hotkey.rs:140-152                                                                                                          | Rust：热键测试非 hermetic（本机其它程序占用 Ctrl+S/Ctrl+Q 导致 manager 成功但空注册）                                                       | FIX013.13 已改为空注册 warn 跳过；外部占用不属产品缺陷，CI 与正常环境不受影响，永久豁免                                                                                                         | 2026-11-22 |
| accel-core/src/util/file_io.rs:16-18；weather.rs:758/779；world_search.rs:500-560；interface.rs:331-336                                           | FIX013.25：空写根、城市名越目录、geocode 坐标范围、`write_text_atomic` 公开、rename 同步 sleep                                              | 用户复核定案：写入根由进程环境自控；城市名来源为 291 表与 Open-Meteo，不含路径分隔符；`fetch_by_coords` 已有定义域校验；`write_text_atomic` 仅内部调用；rename 重试最长 60ms，AV/锁冲突下可接受 | 2026-11-23 |
| accel-app/src/window.rs:1217-1221；accel-app/src/tools/clock.rs:10-30；accel-app/src/font_profile.rs:33-43                                        | FIX013.29：缺字体 cjk 回退、`split_lunar_info` 逆序、sizes 空                                                                               | 字体/token 属构建期资产，程序从未发布；标记顺序由 core 单源保证；sizes 空属静态配置损坏，不在运行期输入面                                                                                       | 2026-11-23 |
| accel-core/src/alarm.rs:197-206,249-280,551-593                                                                                                   | FIX013.22 残余：非法 `created_at` 字符串、空/重复 id                                                                                        | 仅手改/损坏配置可达；UI 构造器与装载类型过滤已覆盖；过期一次性重开已单独修复                                                                                                                    | 2026-11-23 |
| accel-core/src/interface.rs:819-827                                                                                                               | FIX013.26 残余：hero 删除被拒仍发 `ConfigSaved(false)`                                                                                      | 「hero 不能直接删，先 pin 新城市」是产品规则；当前 UI 不暴露该路径                                                                                                                              | 2026-11-23 |
| accel-app/src/pages/countdown.rs:526-528,863-885；accel-app/src/tools/countdown.rs:93-98                                                          | FIX013.31 残余：目标年 9999 时天数 4 位溢出固定槽                                                                                           | 用户保证不会出现 9999 年目标；入口自然范围不产生；不为极端输入改动态槽                                                                                                                          | 2026-11-23 |
| accel-app/src/pages/countdown.rs::draw_footer                                                                                                     | 倒计时页脚名称:时刻 4:6 比例分栏（比例值已 token 化，与闹钟独立）                                                                           | 抽屉定宽，4:6 在定宽内稳定；比例布局用户定案永久豁免（PATCH002）；配套数值已 token 化                                                                                                           | 2026-12-03 |
| accel-app/src/pages/alarm.rs::draw_hero                                                                                                           | 一次性快速闹钟 hero 内容区 7:3 比例分栏（`alarm_quick_hero_split_left/right`）                                                              | 抽屉定宽，用户目测确认 7:3 视觉稳定；比例布局永久豁免（PATCH002）                                                                                                                               | 2026-12-03 |
| accel-app/src/pages/alarm.rs::draw_footer                                                                                                         | 闹钟页脚标签:时间 4:6 比例分栏（`alarm_footer_label_ratio/time_ratio`）                                                                     | 抽屉定宽，用户目测确认 4:6 视觉稳定；比例布局永久豁免（PATCH002）                                                                                                                               | 2026-12-03 |
| accel-app/src/pages/weather.rs::equal_columns                                                                                                     | 天气首块三列均分（1:1:1）                                                                                                                   | 抽屉定宽，用户目测确认三列均分视觉稳定；比例布局永久豁免（PATCH002）                                                                                                                            | 2026-12-03 |
| accel-app/src/pages/clock.rs:1265-1274,1389-1396；accel-app/src/pages/countdown.rs:526-529,764-765；accel-app/src/tools/countdown.rs:15-21        | 4 位天数/2030 年目标溢出固定三位槽                                                                                                          | 用户定案：产品不承认 4 位天数，倒计时写 3 年后属用户输入问题，伪需求不做兼容；代码不改                                                                                                          | 2026-12-04 |
| accel-core/src/alarm.rs:209-218；accel-core/src/interface.rs:314-330                                                                              | 9999-12-31 created_at / 超大 quick duration 的溢出防御                                                                                      | 正常 UI 不可达（快速闹钟 UI 最大 120 分钟；9999 日期仅手改/损坏配置）；用户定案不为不可达路径加防御                                                                                             | 2026-12-04 |
| A009-1/3/5/6；A011-6/8/9；A012-13；A013-8                                                                                                         | A009–A013 观察项：tick 语义/删除竞窗/同名/静态规则/极端入参/DST 残余                                                                        | 毫秒竞窗、手编配置、静态常量、中国无 DST；唯一调用面固定                                                                                                                                        | 2026-12-04 |
| A009-8/10/13；A010-1/5/6/9/10/11/12；A011-2/3/5/7/18；A013-4/5/14/15/17/28；A014-6/7                                                              | A009–A014 观察项：写白名单回退/字段可见性/历史快照/防御常量/每帧查表/bar 溢出/tmp 残留/锁周期/对账/音频/缓存/图表/弹层/文本/日缓存/外观常量 | 缓存非数据源、token 编译期可信、官方常态 24 点、文本长度有限、单实例、外观域                                                                                                                    | 2026-12-04 |
| A011-14/15/24；A012-1/3/5/6                                                                                                                       | A011–A012 观察项：探针常量/default-run/几何下限/日志双源/resolve 两次/0<w<0.5/toast Id                                                      | 探针基建、μs 级开销、min token 兜底、Area 无逐 Id 状态                                                                                                                                          | 2026-12-04 |
| A012-10/11/12；A013-11/19/21/23/25/27                                                                                                             | A011–A013 观察项：纯点击落盘/armed 域/expect/multisampling/重复发代理/i8 盒/GL 锁/固定错误提示/subtitle 预留                                | 设计语义、外观域、静态 token 自控、视觉走查；预留 API 当前无诉求                                                                                                                                | 2026-12-04 |
| A011-22                                                                                                                                           | `format_sound_button_name` 零调用                                                                                                           | FIX006.14/FIX014.16 既有定案保留，测试锚定                                                                                                                                                      | 2026-12-04 |
| A013-10（with_alpha）；A013-22（text 缓存键）                                                                                                     | A014 开头已列为 A013 定案但未入表：`with_alpha` 二次预乘；text_ink/text_metrics 缓存键不含 Context/字体                                     | 当前 token 全 6 位不透明；生产单 Context，install_fonts 早于 UI                                                                                                                                 | 2026-12-04 |
| A015 观察项：`weather.rs:307-316,520-523`；`interface.rs:1397-1406,230-241,1334-1340,783-946,1319-1325`；`alarm.rs:176-180`；`weather.rs:695-730` | secs_token 无上限/RFC3339/socks/Quit retry/同城 force/abort 锁吞/created_at 缺失/城市名缓存键                                               | 构建期 token、旧档兼容、进程退出、last-write-wins、理论路径                                                                                                                                     | 2026-12-04 |
| A015 观察项：`world_search.rs:661`；`file_io.rs:63-77`；`time_dilation.rs:32-33,156`；`audio.rs:21`                                               | is_day 6..18/词法 `..`/+∞ 分类/日缓存与音频锁 expect                                                                                        | UI 未接/正常路径不含/正常 UI 不可达                                                                                                                                                             | 2026-12-04 |
| A015 观察项：`toast.rs:12-20`；`theme.rs:317`；`text_metrics.rs:38`；`text_ink.rs:136`                                                            | toast 600px 断点/未使用参数                                                                                                                 | 设计断点/API 形状；toast Area ID 已在 A012-6 永久表                                                                                                                                             | 2026-12-04 |
| A015 观察项：`logging.rs:83-92`；`platform/hotkey.rs:58-75`；`m.milestone.md:36`                                                                  | init 重复调用/热键全失败仍 Ok/历史 59.5                                                                                                     | 互斥调用、降级设计、历史里程碑                                                                                                                                                                  | 2026-12-04 |
| A016 观察项：`window.rs:1219-1226`                                                                                                                | 250ms 看门狗无条件 `Visible(true)`，不检查 `window_hidden`                                                                                  | 仅 `HIDE_AFTER=0` 等探针极端路径；正式探针 ≥1s                                                                                                                                                  | 2026-12-04 |
| A016 观察项：`main.rs:8-37`                                                                                                                       | `fps_probe` 未安装 panic hook                                                                                                               | 仅 FPS 探针路径；正常启动已装                                                                                                                                                                   | 2026-12-04 |
| A016 观察项：`text_probe.rs:38-49,160-177`                                                                                                        | 与 `layout_probe` 重复 0.5s 节流                                                                                                            | 探针专用、正常模式零影响                                                                                                                                                                        | 2026-12-04 |
| A016 观察项：`theme.rs:138-142`；`ui.json:469`                                                                                                    | `on_accent` 仅测试/必填键消费                                                                                                               | FIX015.28 定向保留的对比度锚定，不是死键                                                                                                                                                        | 2026-12-04 |
| A016 观察项：`weather.rs:586-589`                                                                                                                 | 3 位数温度 `debug_assert` 槽位                                                                                                              | Open-Meteo 常规 °C 不产生 3 位；debug-only，正常数据不可达                                                                                                                                      | 2026-12-04 |
| A016 观察项：`interface.rs:120-123`                                                                                                               | `with_weather` 替换测试客户端后不重放代理策略                                                                                               | 仅测试注入用；生产构造先 `set_proxy_policy`                                                                                                                                                     | 2026-12-04 |
| A016 观察项：`alarm.rs:378-399`                                                                                                                   | `repeat_days` 超大数组规范化 O(n²)                                                                                                          | 正常 UI 最多 7 天；仅手改/损坏配置可构造巨数组                                                                                                                                                  | 2026-12-04 |
| A017 O1：`accel-core/src/time_dilation.rs:38-45`                                                                                                  | 近整数倍率通过校验后 `day_hours` 用未舍入值截断（1.9999999999→47h）                                                                         | 产品 UI/装载均先 `round`；core API 无外部消费者，纯理论缺口                                                                                                                                     | 2026-12-05 |
| A017 O7：`accel-core/src/weather.rs:403-446,769,811-813`                                                                                          | 环境代理首变量非法不继续尝试 `ALL_PROXY`；超龄磁盘缓存只 warn 不删                                                                          | 系统代理探测尽力而为；超龄丢弃是预期；rename sleep 已由 FIX013.25 永久豁免                                                                                                                      | 2026-12-05 |
| A017 O11：`accel-core/src/types.rs:274`                                                                                                           | 协议 v1.3“20 变体”历史计数未能确认                                                                                                          | 历史注释不影响当前枚举行为；下次协议变更时按提交历史核对                                                                                                                                        | 2026-12-05 |
| A017 O12：`accel-app/src/widgets/ring_glow.rs:108-117,560-569`                                                                                    | GL 初始化失败路径可能泄漏 program                                                                                                           | GL 锁已由 A013-11 永久表覆盖；仅初始化失败一次性路径，正常 shader 失败已降级                                                                                                                    | 2026-12-05 |
| A017 O13：`accel-app/src/bus.rs:581-585`；`pages/settings.rs:201-238`                                                                             | 代理草稿成功后关闭设置再发一次 `SetWeatherProxy`                                                                                            | 草稿是用户意图；多一次幂等落盘，无错误值                                                                                                                                                        | 2026-12-05 |
| A017 O18：`accel-core/src/weather.rs:531`；`world_search.rs:149`                                                                                  | `weather_cache/` 与 `world_cache.sqlite` 路径名硬编码                                                                                       | AGENTS 明示固定数据资产，改名需连带动 asset/seed，非普通调参                                                                                                                                    | 2026-12-05 |
| A017 O20：`accel-app/src/pages/countdown.rs:1193-1198`                                                                                            | `time_error` 为真且 `err_msg` 空时回退“输入错误！”                                                                                          | 防御性死分支，当前不可达，无行为影响                                                                                                                                                            | 2026-12-05 |
| A017 O21：`accel-app/src/window.rs:159-161`；`Cargo.toml:42`                                                                                      | 首帧门控措辞偏差；`Win32_UI_Controls` 无直接引用                                                                                            | 首帧 <16ms/看门狗覆盖；feature 删除影响未验证（release subsystem 另列条件）                                                                                                                     | 2026-12-05 |
| A018 O7：`accel-core/src/settings.rs:166,245-250`                                                                                                 | 旧档 hero 默认取 base 首项而非 pins 首项                                                                                                    | 无升级需求；旧档仅开发环境；保持 base 默认可预测                                                                                                                                                | 2026-12-05 |

### ② 条件豁免（触发条件变化时重新评估）

| 文件:行号                                                                                                  | 描述                                                                            | 触发条件                                                                            | 定案日期   |
| ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- | ---------- |
| utils/dataclass_utils.py:35-36                                                                             | 未知注解形态放行（未来新字段类型可能绕过过滤）                                  | 新增非基础类型字段（date/嵌套 dataclass 等）时重评                                  | 2026-09-13 |
| utils/dataclass_utils.py                                                                                   | get_type_hints 每次 from_dict 重解析                                            | 字段类型多样化致实测卡顿时重评                                                      | 2026-09-13 |
| utils/file_utils.py:61                                                                                     | tmp 文件名仅 pid，同进程双线程写同路径竞态                                      | 引入多进程/多线程写同一配置文件时重评                                               | 2026-09-13 |
| config/settings.py:102-106                                                                                 | save 的 json.dumps TypeError 穿透（仅捕 ValueError/OSError）                    | 配置值允许出现不可序列化对象时重评                                                  | 2026-09-13 |
| config/static/static_config.py:27-33                                                                       | config.json 额外分类静默丢弃                                                    | 新增配置分类需被消费时重评                                                          | 2026-09-13 |
| modules/time_dilation.py:79                                                                                | tick 下限钳 1ms 仅当 rate>1000 可达                                             | rate_max 配置 >1000 时重评                                                          | 2026-09-13 |
| config/settings.py                                                                                         | get_alarms 浅拷贝仅隔离外层，内层 dict 共享引用                                 | 出现对内层 dict 的写路径时重评                                                      | 2026-09-13 |
| ui/gl/shaders.py:78                                                                                        | r_cap 量纲混合（y 基准半径 vs x 基准宽度）                                      | 玻璃面半径 > 半窗宽时可达（当前胶囊 r=h/2 不可达）                                  | 2026-09-13 |
| accel-core/src/interface.rs:549-551                                                                        | Rust：每调用 settings::load（无配置缓存，磁盘 IO）                              | 调用点扩展到逐帧/高频路径时重评                                                     | 2026-10-18 |
| accel-core/tests/parity.rs:571                                                                             | Rust：夹具 parity 未含 world_cities 表断言（该表由内联单测覆盖）                | 为 world_cities 建 golden 夹具时重评                                                | 2026-10-18 |
| rs/fixtures/README.md:13-14                                                                                | Rust：「双跑 sha256 可再生性检验」依赖已归档导出脚本（库内不可复现）            | 夹具再生脚本重新入库时重评                                                          | 2026-10-18 |
| accel-core/src/util/file_io.rs:37-41                                                                       | Rust：不存在路径仅词法规范化，不解析符号链接（理论可经 symlink 越白名单写）     | 引入用户可控的外部写入路径／可配置写入根时重评                                      | 2026-10-18 |
| accel-core/src/interface.rs:880-890                                                                        | FIX013.26 残余：`AddWorldCityEntry` 的 SQLite 失败发 `ConfigSaved(false)`       | SQLite 写入失败成为常见路径，或 `ConfigSaved` 改三态事件时重评                      | 2026-11-23 |
| accel-core/src/time_dilation.rs:100-125；accel-app/src/window.rs:1569-1571                                 | FIX013.28 残余：365× 高倍率 tick 开销                                           | 目标硬件 365× 实测 CPU 不可接受、`rate_max` 上调、或引入省电模式时重评              | 2026-11-23 |
| accel-app/src/pages/countdown.rs:275                                                                       | FIX013.31 残余：560×420 最小窗 + 有目标时列表整体不绘制                         | 最小窗高下调、倒计时固定头增高、或增加紧凑模式时重评                                | 2026-11-23 |
| accel-app/src/widgets/toast.rs:144-166；pages/countdown.rs:366-412,424-441,709-728；pages/world.rs:840-998 | FIX013.36：自绘可点控件无 `has_focus` 焦点环                                    | 键盘无障碍成为发布要求、开始宣传 Tab 导航、或焦点环设计重启用时重评                 | 2026-11-23 |
| accel-app/src/pages/world.rs:402-437,796-881,929-981                                                       | A014 P3-3：世界长地名/候选文本溢出                                              | 需要覆盖全部长地名并建立可测宽度预算时重评；当前无法穷举所有长地名，逐个 fit 无意义 | 2026-12-04 |
| accel-app/src/pages/alarm.rs、clock.rs、countdown.rs、world.rs、weather.rs 的每帧克隆/行高度量             | A014 P3-12：每帧克隆/重复度量                                                   | 列表规模显著扩大、FPS/帧时间探针显示分配热点、或 365× CPU 不可接受时重评            | 2026-12-04 |
| accel-core/src/interface.rs:816-944                                                                        | A009-4：天气任务 panic 不自摘，条目滞留                                         | fetch 链路出现 panic 点或重试链滞留时重评                                           | 2026-12-04 |
| accel-core/src/weather.rs:123-164                                                                          | A013-1：极地 sunrise/sunset null 拒绝整个 daily                                 | 城市表扩到纬度 66.5+ 时重评                                                         | 2026-12-04 |
| accel-core/src/world_search.rs:36,47-98                                                                    | A013-3：CITY_SEED_COUNT/PREFERRED 硬编码                                        | 城市表更新时重评                                                                    | 2026-12-04 |
| accel-core/src/weather.rs:877-915                                                                          | A013-6：fetch_json_url 不校验 scheme/host                                       | 新增调用方或外链输入时重评                                                          | 2026-12-04 |
| accel-app/src/platform/notify.rs:31-36；bus.rs:350-356                                                     | A013-12/A014-12：WinRT toast 线程无 CoInitialize                                | 真机通知失效或换库时重评                                                            | 2026-12-04 |
| accel-core/src/world_search.rs:644-648                                                                     | A013-16：day_label 只映射 −1/0/+1                                               | 出现极端本地时区组合时重评                                                          | 2026-12-04 |
| accel-core/src/alarm.rs:539-559                                                                            | A014-1：take_missed_since 不查 last_triggered（含启动/gap 跨路径去重）          | 系统时钟回拨成为可达路径时重评                                                      | 2026-12-04 |
| accel-core/src/interface.rs:249-255                                                                        | A014-2：save_config_now 每次推 last_run_at                                      | 异常崩溃窄窗漏报成为关注点时重评                                                    | 2026-12-04 |
| accel-core/src/interface.rs:397-442                                                                        | A014-3：自定义城市 SQLite/配置双写无事务                                        | IO 失败成为常见路径时重评                                                           | 2026-12-04 |
| accel-app/src/widgets/ring_glow.rs:99,532                                                                  | A014-9：GL 对象全局 static 无重建                                               | eframe 生命周期改变或 GL context 重建时重评                                         | 2026-12-04 |
| accel-app/src/logging.rs:81-82,210-211；platform/tray.rs:59-65                                             | A014-10：日志无保留天数/托盘首 1s default_rate                                  | 产品要求日志保留或托盘首屏精度时重评                                                | 2026-12-04 |
| accel-app/src/window.rs:522-529,884-885                                                                    | A014-11：跨 DPI 存档坐标偏移                                                    | 多 DPI 显示器实测时重评                                                             | 2026-12-04 |
| accel-core/src/interface.rs:952-954,249-254                                                                | FIX015.05：Clock 注入未覆盖 AddAlarm/save                                       | 需要虚拟时钟覆盖 AddAlarm/save 的行为级测试时重评                                   | 2026-12-04 |
| accel-core/src/settings.rs:271-283                                                                         | FIX015.07：pin 迁移依赖 CITIES 初始化顺序                                       | 新增直接 `settings::load` 调用者或调整构造顺序时重评                                | 2026-12-04 |
| accel-core/src/world_search.rs:644-649                                                                     | FIX015.10：day_rel 只映射 ±1 天                                                 | 世界表扩到更多极端时区、本机时区变化或日期标签产品化时重评                          | 2026-12-04 |
| accel-app/src/window.rs:354-359；bus.rs:393-409                                                            | FIX015.15：天气命令丢弃/hero 切换后 loading 残留                                | `CmdQueue` 满/通道关闭成为可复现问题，或 loading 卡死被实测                         | 2026-12-04 |
| accel-app/src/widgets/rate_strip.rs:197-215                                                                | FIX015.18：键盘倍率 pending 未跨页 flush                                        | 崩溃/强杀丢倍率成为实际问题，或正常退出 SaveNow 不再写回 rate                       | 2026-12-04 |
| accel-app/src/theme.rs:22-34；digits.rs:78-82；icons.rs:156-181；text_ink.rs:147-183                       | FIX015.20：每帧分配/重复度量                                                    | FPS/帧时间探针显示热点、图标/列表规模扩大或低端机卡顿                               | 2026-12-04 |
| accel-app/src/platform/mod.rs:42-80；hotkey.rs:21-45                                                       | FIX015.25：非 Windows 桩缺 `shortcut_specs`/`parse_binding`                     | 非 Windows 成为支持目标或共享调用方使用这两个 API                                   | 2026-12-04 |
| accel-core/src/interface.rs 测试；accel-app/src/bus.rs 测试                                                | FIX015.27：SaveNow/retry/hero/并发保存与 bus Toggle/Cancel 缺集成测试           | 下次修改这些路径或发布加固前                                                        | 2026-12-04 |
| accel-core/src/alarm.rs:486-515                                                                            | A015：一次性→一次性改时间不刷新 `created_at`                                    | 开放时间编辑时重评                                                                  | 2026-12-04 |
| accel-core/src/world_search.rs:506-514                                                                     | A015：`entry_by_name` 走 SQLite/1s busy_timeout 可能卡 tick                     | 切城/设 hero 出现 1s 级卡顿时重评                                                   | 2026-12-04 |
| accel-core/src/world_search.rs:800-815                                                                     | A015：`row_to_city` 固定 `feature_code=""`                                      | 对内置表跑 `passes_city_filter` 时重评                                              | 2026-12-04 |
| accel-core/src/world_search.rs:224-231,240,264                                                             | A015：seed 直写 + 固定 tmp 名                                                   | 引入单实例守卫/多实例同启成为真实场景时重评                                         | 2026-12-04 |
| accel-app/src/pages/settings.rs:192-238；window.rs:495-554                                                 | A015：代理草稿仅 lost_focus/Enter/关闭沿提交                                    | 真机确认焦点在字段时退出丢草稿                                                      | 2026-12-04 |
| accel-core/src/interface.rs:258,1042-1053；accel-app/src/window.rs:116-125                                 | FIX016.05：启动 5s 内保存覆盖 `last_run_at`，可能漏补前序错过闹钟               | 真机出现漏补，或日志证明启动 5s 内 SaveNow 稳定覆盖基线                             | 2026-12-04 |
| accel-core/src/interface.rs:804-806,825-829,929-947                                                        | FIX016.12：快速切城旧在飞链使当前 hero 失去快速重试                             | 真实 A→B→A→B + 网络失败复现或日志可见                                               | 2026-12-04 |
| accel-core/src/data/world_cities.rs:7-14；world_search.rs:819-832                                          | FIX016.16：多音字拼音/首字母不完整（重庆/柏林等）                               | 真实用户反馈具体城市搜索失败时补别名表                                              | 2026-12-04 |
| accel-core/src/alarm.rs:537-555,296-306                                                                    | FIX016.18：一次性闹钟恰计划分钟 00 秒启用可能僵尸                               | VirtualClock 复现或真机漏响                                                         | 2026-12-04 |
| accel-app/src/theme.rs:3,200；ui.json:460,486；pages/world.rs:378-382,441,474,519                          | FIX016.19：hover 行 `text_meta` 对比度 4.42:1（用户目测良好，接受）             | 无障碍成为发布要求或视觉反馈可读性时重评                                            | 2026-12-04 |
| accel-app/src/bus.rs:612-621；accel-core/src/audio.rs:72-96；platform/notify.rs:35                         | FIX016.21：自定义铃声失败无预设回退（当前无 UI 选择器）                         | 恢复自定义铃声选择器或旧配置用户反馈无声时重评                                      | 2026-12-04 |
| accel-app/src/window.rs:1366-1371,1390-1401                                                                | FIX016.22：非 MiSans 字体族仍注册 MiSans 字重（当前 token=MiSans）              | 实际更换 `font_family` 时重评                                                       | 2026-12-04 |
| accel-app/src/pages/countdown.rs:1061-1067,1167-1179；bus.rs:272-281；interface.rs:1124-1137               | FIX016.24：倒计时 pending 在后端拒绝/保存失败时阻止重试                         | 真实保存失败后复现添加按钮失效                                                      | 2026-12-04 |
| accel-app/src/pages/world.rs:77-81,133-135；accel-core/src/settings.rs:270-272                             | FIX016.26：未知 world pin 被页面隐藏且不可删（旧档/手编）                       | 迁移旧配置或 custom 快照读取失败时重评                                              | 2026-12-04 |
| accel-app/src/pages/weather.rs:550-556                                                                     | FIX016.27：逐小时短数据时间轴重复标签（API 常态 24 点）                         | 真实 API/桩返回 <4 点时重评                                                         | 2026-12-04 |
| accel-app/src/pages/world.rs:1074-1081；accel-core/src/interface.rs:1084-1093                              | FIX016.28：世界搜索添加失败无明确反馈（非法旧缓存候选）                         | 非法候选/旧 SQLite 数据实际出现时重评                                               | 2026-12-04 |
| accel-app/src/y.problems.md #16（AM/PM 胶囊对比度）                                                        | AM/PM 金色文字压在橙红/淡蓝胶囊上对比度偏低                                     | 无障碍成为发布要求，或用户反馈小字不可读时重评                                      | 2026-12-04 |
| accel-app/src/y.problems.md #17（金圈跨日颜色跳变）                                                        | 金圈跨日颜色从尾色直接跳回首色                                                  | 视觉走查提出，或高倍率下颜色跳变被用户注意时重评                                    | 2026-12-04 |
| accel-core/src/world_search.rs:242-260                                                                     | `SELECT *` 依赖 city 列序                                                       | city 表新增/调整列或更换 seed 时重评                                                | 2026-12-04 |
| accel-core/src/interface.rs:483-506                                                                        | geocode 缓存键不含人口阈值/解析规则版本                                         | 下调 `world_search_min_population` 或改解析规则时重评                               | 2026-12-04 |
| accel-core/src/interface.rs:1174-1186                                                                      | Tick 事件发送背压（事件通道满时主循环暂停命令）                                 | UI 线程长阻塞、隐藏高倍率下出现命令延迟/退出保存超时时重评                          | 2026-12-04 |
| accel-core/src/world_search.rs:663-667,292-301                                                             | FIX017.02：旧库 `user_version=1` 缺列不补，重建 SQL 也失败                      | 发现/用户报告缺列旧库（world 搜索 `no such column`、自定义城市丢失）                | 2026-12-05 |
| accel-core/src/weather.rs:879-887,916-917                                                                  | FIX017.04：有代理时 geocode 无外层重试                                          | 代理用户报告世界搜索瞬时失败，或日志显示 geocode 失败率显著                         | 2026-12-05 |
| accel-core/src/world_search.rs:982-991                                                                     | FIX017.05：全角标点/emoji 仍发 geocode                                          | 真实用户反馈此类输入造成明显困扰                                                    | 2026-12-05 |
| accel-app/src/widgets/toast.rs:126-135                                                                     | FIX017.06：toast >5 行静默截断                                                  | 实际出现 >5 行 toast（长错误链）                                                    | 2026-12-05 |
| accel-app/src/pages/alarm.rs:855-872                                                                       | FIX017.09：重复按钮整卡快照回写竞态                                             | 用户报告快速连点丢重复设置                                                          | 2026-12-05 |
| accel-app/src/bus.rs:395-413                                                                               | FIX017.11：CmdQueue `pending` 非空时新命令越过                                  | 单帧命令 >64 或实测命令乱序/几何丢失                                                | 2026-12-05 |
| accel-app/src/window.rs:1174-1185                                                                          | FIX017.15：UI_SHOT 默认几何在高 DPI 小屏被夹到最小窗                            | 高 DPI/小屏未传 geometry 的截图任务                                                 | 2026-12-05 |
| config/static/holidays.json:20,50-52,83-85,118-119                                                         | FIX017.18：节假日跨度口径不一致                                                 | 2027 官方排班公布或用户报告节日 chips 缺失                                          | 2026-12-05 |
| accel-core/src/interface.rs:274-284,1436-1445                                                              | FIX017.20：`last_run` 非法时静默跳过补提醒                                      | 损坏/小数秒 `last_run_at` 真实出现                                                  | 2026-12-05 |
| accel-core/src/chinese_calendar.rs:240-290                                                                 | A017 O4：启动/跨日 `year_chips` 执行两次，无日期缓存                            | 启动/跨日实测时延成为问题                                                           | 2026-12-05 |
| accel-core/src/chinese_calendar.rs:244-280                                                                 | A017 O5：同日法定/传统节日传统名覆盖；国庆跨度可折叠成两个“国庆节”              | 节日 chips 产品化、视觉走查或用户反馈                                               | 2026-12-05 |
| accel-core/src/world_search.rs:864-904                                                                     | A017 O8：`parse_geocode` 与 `valid_geocode_entry` 重复同一套校验                | 修改 geocode 字段/规则时重评                                                        | 2026-12-05 |
| accel-core/src/world_search.rs:305-315                                                                     | A017 O9：重建城市库先删旧文件再 rename；失败时旧库不可用（有 `.bak`）           | AV/磁盘满导致 rename 失败，或自定义城市丢失                                         | 2026-12-05 |
| accel-core/src/world_search.rs:962-972                                                                     | A017 O10：筛选未排除 `PPLA2`，与“县城不出现”文档有口径差                        | 产品确认 PPLA2 应排除，或用户反馈县城候选                                           | 2026-12-05 |
| accel-app/src/pages/world.rs:176,240,369,460,480,839,850,914                                               | A017 O14b：每行重复 `Local::now().date_naive()`，跨午夜单帧可能不一致           | 并入 A014 P3-12；午夜边界被用户注意时重评                                           | 2026-12-05 |
| accel-app/src/pages/world.rs:721-725                                                                       | A017 O15：世界搜索弹层状态离页不清理                                            | 用户反馈再次进入世界页重开旧弹层                                                    | 2026-12-05 |
| accel-core/src/interface.rs:405-410                                                                        | A017 O16b：`RemoveWorldCity` 配置已存、SQLite 删除失败仍发 `ConfigSaved(false)` | SQLite 删除失败成为常见路径，或需要三态回执                                         | 2026-12-05 |
| accel-core/src/audio.rs:17-31,47-66                                                                        | A017 O17：静态音频流不随设备热插拔重建；同分钟多闹钟叠加                        | 用户反馈设备切换无声，或多闹钟同分钟叠加                                            | 2026-12-05 |
| accel-core/src/settings.rs:174-201；accel-app/src/pages/countdown.rs:801-805,993-997                       | A017 O19：装载期不去重倒计时同名目标                                            | 旧档/手改配置出现同名，导致 ID 冲突/删除全部                                        | 2026-12-05 |
| accel-app/src/main.rs:1-5                                                                                  | A017 O21b：release 无 Windows GUI subsystem                                     | 确定打包/双击发布形态时                                                             | 2026-12-05 |
| accel-core/src/world_search.rs:983-1015；`rs/assets/world_cache.sqlite`                                    | A018 O1：ASCII/变音符号搜索不命中                                               | 真实用户反馈 ASCII 英文搜索失败，或英文搜索成为卖点                                 | 2026-12-05 |
| accel-core/src/alarm.rs:623-666                                                                            | A018 O4：旧档同时间同标签闹钟装载不去重                                         | 重复闹钟造成实际困扰/双响投诉，或产品明确禁止重复                                   | 2026-12-05 |

---

## 附录（审计报告归档区）

> 格式：`## 附录 A{NNN}：全量代码审计报告（第N轮，YYYY-MM-DD）`，编号 `A001` 起递增（取号：搜索本文档 `## 附录 A\d{3}` 最大值 +1）。
> 审计执行见 `.agents/skills/audit-project`，归档流程见 `.agents/skills/audit-report`，修复任务组 `FIX{NNN}` 写入 `x.progress.md` 的审计修复收口归档区。

## 附录 A001：全量代码审计报告（第 1 轮，2026-09-10；2026-09-11 归档）

> 范围：main.py + config/ data/ modules/ ui/ utils/ tests/ 全部 42 个 .py/.json 文件全文通读（三路并行子审计 + 主会话高严重度逐条亲核与行号抽查）
> 方式：只读审计，未修改任何代码；豁免定案清单当时为空，无已定案豁免项
> 状态：✅ 已修复（2026-09-11，FIX001 任务清单见 x.progress.md，版本 V0.4.7.4）

### 零、回归复核清单

> 无上轮 A 编号报告（首轮），改为对照最近 4 个版本提交复核改动引入问题。

| 来源提交                     | 结论（现状/证据）                                                                                                             |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| 2638a09（V0.4.7.0 安全加固） | ⚠️ 引入回归 1 项：gaierror 逃逸降级契约（P1-1）；write_json 越界校验对全部调用方成立（settings.py:67 + tests 3 处），无漏改   |
| 6f29d47（V0.4.7.1）          | ⚠️ 漏改：T001.1 仅落地 GUI 侧动态周期，CLI sleep 硬编码残留（P2-8）；死 import 与失实注释各 1（P3-25/26）                     |
| 05273bd（V0.4.7.2 监控）     | ✅ 装配时机、crash 日志清理、句柄防 GC 均正确；边界项 `--version` 日志副作用（P3-9）                                          |
| bd0c5e4（V0.4.7.3）          | ✅ 快捷键/预设信号链/动画/tooltip 实现正确无双发；⚠️ 子进程测试写真实用户配置无还原（P2-5，实施当日实际发生并手工还原，确证） |

### 一、P0-P3 修复清单

#### P0（启动崩溃 / 不可逆数据丢失，确定性复现）

| 文件:行号                                            | 类型     | 描述                                                                                                                                                | 建议                                                                                          | 性质 | 影响面          |
| ---------------------------------------------------- | -------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- | ---- | --------------- |
| utils/file_utils.py:36                               | 1 正确性 | `read_json` 异常捕获漏 `UnicodeDecodeError`（ValueError 子类，两者均不捕获）：配置含非 UTF-8 字节（GBK 记事本保存）时异常穿透 import 链，启动即崩溃 | except 补 `UnicodeDecodeError`                                                                | 新增 | 配置体系/跨模块 |
| config/settings.py:57-70 + utils/file_utils.py:59-61 | 13+2     | 损坏配置静默重置为默认值 + 任一保存即以默认值覆盖旧文件（闹钟/倒计时/城市记忆不可恢复丢失）；`write_text` 非原子写入加剧闭环                        | 损坏时先转存 `.bak` 再兜底；写入改临时文件+rename 原子替换（同步改 test_corrupted_json 断言） | 新增 | 配置体系        |

#### P1（功能确定性失效）

| 文件:行号                                   | 类型        | 描述                                                                                                                                                                                           | 建议                                                             | 性质         | 影响面                    |
| ------------------------------------------- | ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- | ------------ | ------------------------- |
| modules/weather_service.py:76, 111-117, 133 | 13 错误策略 | V0.4.7.0 引入回归：`socket.getaddrinfo` 的 `gaierror` 不在 retry_call 白名单也不在降级 except → 断网/DNS 故障 0 重试且抛异常而非承诺的 `None`（加固前经 urlopen 包装为 URLError 可重试可降级） | retry 与降级 except 均补 `socket.gaierror`                       | 新增（回归） | 天气服务                  |
| modules/chinese_calendar.py:60              | 1 正确性    | `HOLIDAY_TRANSLATION` 仅映射 7 个 Holiday 英文名中的 2 个：春节/清明/端午/中秋/抗战胜利日泄漏英文（实测 2025-01-30 显示 "Spring Festival"）                                                    | 按库常量补全 7 项映射                                            | 新增         | 农历日历                  |
| ui/panels/weather_panel.py:74-79, 143-149   | 1 正确性    | 默认城市启动时不触发天气查询：`setCurrentText` 在信号连接前执行、恢复 last_city 文本未变化不发射信号 → 天气区悬挂"获取天气中..."最长 30 分钟                                                   | `__init__` 尾部或 `set_city` 未变化分支显式调 `update_weather()` | 新增         | GUI 面板                  |
| ui/alarm_dialog.py:29, 56-74, 104-133       | 1 正确性    | `sound_combo` 无 `currentIndexChanged` 监听：自定义铃声闹钟选任何预设铃声被静默忽略（自定义→预设方向完全不可用）；自定义闹钟打开时按钮不回填文件名                                             | combo 切换回调复位 `sound_type="preset"`；编辑模式回填按钮文案   | 新增         | 闹钟服务/GUI 面板         |
| modules/time_dilation.py:53-64              | 2 防御      | 构造只校验 `rate_min` 不校验 `rate_max` 且失败 raise 不回退：脏配置（rate<1.0、非数值）经 ui/main_window.py:64 原样传入 → 启动即崩溃；超大值另致 1000Hz 轮询                                   | 补上限校验或超界回退 default_rate 并记日志                       | 新增         | 时间膨胀/主流程编排(main) |

#### P2

| 文件:行号                                                                                    | 类型        | 描述                                                                                                                                                                            | 建议                                                                                                        | 性质         | 影响面                   |
| -------------------------------------------------------------------------------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------ | ------------------------ |
| modules/alarm_service.py:116-120 + ui/panels/alarm_panel.py:154-160                          | 2 防御      | `created_at=None`（脏配置可构造成功）时 `fromisoformat` 抛 `TypeError` 穿透 QTimer 槽（实测 TypeError）→ PyQt6 槽内未捕获异常将中止应用；与 S10 A2 修复模式不一致（同场景漏改） | except 改 `(ValueError, TypeError)`                                                                         | 新增         | 闹钟服务                 |
| utils/dataclass_utils.py:15-24 + config/settings.py:27-54 + modules/alarm_service.py:130-133 | 2 防御      | dataclass 反序列化无运行时类型校验（同根因合并）：`theme:null`、`time_dilation_rate:"abc"` 静默载入回写；`repeat_days:["1"]` 构造成功但星期匹配恒 False（实测，闹钟永不重复响） | from_dict 增加逐字段类型校验，非法回退默认                                                                  | 新增         | 配置体系/闹钟服务/跨模块 |
| ui/main_window.py:104-106, 257 + ui/panels/countdown_panel.py:167-171                        | 1 正确性    | 恢复的倒计时目标未填 `countdown_target_date`（None）→ `get_target_text` 返回空 → 下一次正常退出即把持久化值清空（跨会话数据丢失）                                               | 恢复时同步解析填充 date（不启动计时），或改"有文本即返回"                                                   | 新增         | GUI 面板                 |
| ui/main_window.py:117, 251-258                                                               | 1+3         | 主题选择完全不持久化：`is_dark_theme=False` 硬编码、save_settings 不写 theme；`base.json default_theme` 与 `UserConfig.theme` 成互喂死链路（全仓 grep 证实无其他读写点）        | init 读配置、切换时持久化                                                                                   | 新增         | GUI 面板/配置体系        |
| tests/test_rate_presets.py:20-92                                                             | 12 测试卫生 | 子进程测试写真实 user_config.json 且无还原（conftest 隔离对子进程无效），每次跑 pytest 都把用户倍率改成 10.0                                                                    | 子进程内重定向配置路径（环境变量注入临时目录），与 conftest 共用机制                                        | 新增         | 测试                     |
| ui/themes.py:89, 180 + ui/system_tray.py:41                                                  | 3 硬编码    | QSS 按钮文本 `color: white` 与托盘指针 `QColor("white")` 硬编码（"该进配置未进"，不可豁免）                                                                                     | ui.json 增白色系键并接入 `_apply_colors`                                                                    | 新增         | GUI 面板/托盘与音频      |
| modules/weather_service.py:119-127                                                           | 2 防御      | Open-Meteo 响应字段缺失时默认 0：接口变更时显示"晴 0.0°C"假数据而非失败                                                                                                         | 字段缺失视为失败返回 None                                                                                   | 新增         | 天气服务                 |
| modules/time_dilation.py:173, 176                                                            | 3 硬编码    | CLI 循环硬编码 `sleep(1.0)`/`sleep(0.01)`，`clock_tick_ms` 与 `tick_interval_ms` 被 CLI 旁路（T001.1 计划口径含 CLI，漏改）                                                     | `run_live_clock` 消费 `tick_interval_ms`                                                                    | 新增（漏改） | CLI/时间膨胀             |
| modules/weather_service.py:88, 115-116                                                       | 3 硬编码    | `timeout=10`/`retries=3`/`delay=1.0` 网络参数硬编码                                                                                                                             | 入 base.json                                                                                                | 新增         | 天气服务/配置体系        |
| utils/file_utils.py:42 vs 62                                                                 | 2+11        | 缓存键不一致：读用未 resolve 路径、写清缓存用 resolve 后路径（V0.4.7.0 改动残留）；当前调用方恰好全部规范化故未触发                                                             | 三处统一 `Path(path).resolve()` 为键                                                                        | 新增         | utils 公共契约           |
| utils/logger.py:33-40                                                                        | 2 防御      | 跨天重开日志文件无异常防护：重开失败后文件日志通道静默永久失效直至重启                                                                                                          | 重开段包 `try/except OSError` 降级                                                                          | 新增         | 日志                     |
| config/settings.py:65-70 + ui/main_window.py:170                                             | 10+13       | 保存失败静默：磁盘满/只读时 `save_config` 返回 False，`_save_alarms`/`save_settings` 等调用方全部忽略返回值，用户无感知且内存磁盘持续分叉                                       | 失败上浮 UI 提示                                                                                            | 新增         | 配置体系/GUI 面板        |
| modules/alarm_service.py:114-121 + ui/alarm_dialog.py:116-117                                | 1/2 语义    | 一次性闹钟"仅创建当天触发"（S8.4 定案）副作用：创建时设定时间已过今日则永不触发且 UI 持续显示启用；对话框无日期选择无法表达"明天的一次性"                                       | **已定案修复（2026-09-11 用户确认）：创建时已过今日时间自动顺延次日触发（语义变更，需回归 S8.4 相关用例）** | 新增         | 闹钟服务                 |

#### P3（低）

| #   | 文件:行号                                                  | 类型 | 描述                                                                                                                        | 建议                                                        | 性质         | 影响面           |
| --- | ---------------------------------------------------------- | ---- | --------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- | ------------ | ---------------- |
| 1   | modules/alarm_service.py:78 + ui/panels/alarm_panel.py:219 | 2    | 越界 `repeat_days=[9]` 可致启动 IndexError【需验证】                                                                        | `__post_init__` 过滤 0-6                                    | 新增         | 闹钟服务         |
| 2   | modules/weather_service.py:66, 88                          | 8    | `_OPENER` 全局复用理论性线程安全【需验证】                                                                                  | 每任务构建或注释声明单线程假设                              | 新增         | 天气服务         |
| 3   | main.py:44-50, 71-76                                       | 1    | CLI `--rate 2.05` 等非 0.1 步进值被银行家舍入静默吸附且方向不一致，帮助文本未说明粒度（实机验证）                           | 帮助文本注明 0.1 步进或显式提示                             | 新增         | CLI              |
| 4   | ui/panels/clock_panel.py:104-106                           | 6    | 提示"必须大于1.0"与闭区间校验矛盾，且预设"工作 1.0x"即取该值                                                                | 文案改"必须不小于"                                          | 新增         | GUI 面板         |
| 5   | ui/system_tray.py:64                                       | 3    | 托盘菜单初始倍率硬编码 "2.0x"                                                                                               | 取 `base["default_rate"]`                                   | 新增         | 托盘与音频       |
| 6   | ui/panels/weather_panel.py:143-149                         | 1    | 列表外 `--city` 时下拉框显示旧城市而查询按实际城市                                                                          | combo 只读展示实际城市                                      | 新增         | GUI 面板         |
| 7   | ui/panels/clock_panel.py:190-215                           | 9    | 滑杆拖动每格重建实例+写盘（2.0→10.0 约 80 次写盘）；`apply_acceleration` 显式 emit + setValue 再 emit 双发（幂等但冗余 IO） | sliderReleased 再发/写盘去抖；删显式 emit 统一走 `set_rate` | 新增         | GUI 面板         |
| 8   | ui/panels/countdown_panel.py:194, 243                      | 9    | 选择器对话框重复打开累积未释放子 QDialog                                                                                    | `exec()` 后 `deleteLater()`                                 | 新增         | GUI 面板         |
| 9   | main.py:19-22, 68                                          | 2    | `--version/--help` 仍创建当日日志文件（setup_logging 先于 parse_args）                                                      | setup_logging 移至 parse_args 后                            | 新增         | 主流程编排(main) |
| 10  | ui/panels/world_clock_panel.py:82-84                       | 13   | `logger.error` 无堆栈，与他处同类回调 `logger.exception` 风格不一                                                           | 统一 `logger.exception`                                     | 新增         | GUI 面板         |
| 11  | modules/time_dilation.py:47-52                             | 6    | 类属性用 docstring 当注释（S10 P5 清理残留）                                                                                | 改 `#` 注释                                                 | 新增         | 时间膨胀         |
| 12  | modules/chinese_calendar.py:5                              | 5    | `Tuple` import 未使用                                                                                                       | 删除                                                        | 新增         | 农历日历         |
| 13  | modules/chinese_calendar.py:11                             | 5    | `SHI_CHEN` 条目 `(23, 1, "子时")` 恒 False 死数据（结果靠 else 兜底，正确但误导）                                           | 改 `(23,24)`+`(0,1)` 或注释说明                             | 新增         | 农历日历         |
| 14  | modules/weather_service.py:102-108 vs 42-43                | 4    | URL 字面量与 `_API_SCHEME/_API_HOST` 白名单双源维护                                                                         | URL 用常量拼接                                              | 新增         | 天气服务         |
| 15  | modules/alarm_service.py:174-176                           | 2    | `_last_triggered` 仅内存，同分钟重启重复响（窗口极窄）                                                                      | 持久化或豁免定案                                            | 新增         | 闹钟服务         |
| 16  | modules/alarm_service.py:250-259                           | 10   | `from_dict_list` 丢弃损坏条目无日志                                                                                         | logger.warning                                              | 新增         | 闹钟服务         |
| 17  | modules/alarm_service.py:147-149 vs 59                     | 12   | 声音兜底元组与 CLASSIC 条目字面量重复（且不可达）                                                                           | 兜底改引用 CLASSIC                                          | 新增         | 闹钟服务         |
| 18  | data/timezones.py:19                                       | 6    | 说明区写"供 ui/main_window.py 使用"，实际消费方是 world_clock_panel                                                         | 更新说明区                                                  | 新增         | 文档             |
| 19  | utils/logger.py:46 vs utils/monitor.py:18                  | 12   | crash 前缀双源（改一处即永不清理）                                                                                          | 常量单源化                                                  | 新增         | 日志             |
| 20  | utils/logger.py:15, 64                                     | 12+3 | backup_days 代码默认值与 base.json 双处维护；日志级别未配置化                                                               | level 入 base.json                                          | 新增         | 日志/配置体系    |
| 21  | config/static/static_config.py:21-28                       | 13+6 | config.json 缺失/损坏抛 KeyError/AttributeError，与注释承诺的 RuntimeError 不符                                             | 显式校验映射表                                              | 新增         | 配置体系         |
| 22  | config/settings.py:23                                      | 5    | `CONFIG_DIR` 死常量（仅测试 monkeypatch）                                                                                   | 删除或让 CONFIG_FILE 派生                                   | 新增         | 配置体系         |
| 23  | utils/monitor.py:54-55                                     | 2    | excepthook 直接覆盖不链式保留原钩子（当前无冲突方）                                                                         | 保存并调用 `_previous` 钩子                                 | 新增         | 日志             |
| 24  | config/settings.py:99-112                                  | 5+6  | 旧 latin1 几何格式兼容层疑似死代码【需验证存量文件】                                                                        | 验证后按"不留废弃方案"清理                                  | 新增         | 配置体系         |
| 25  | ui/panels/countdown_panel.py:19                            | 5    | `Qt` import 死代码（V0.4.7.1 重构遗留）                                                                                     | 移除                                                        | 新增（漏改） | GUI 面板         |
| 26  | ui/main_window.py:132                                      | 6    | "100ms 定时器驱动"注释失实（周期已随倍率联动）                                                                              | 更新注释                                                    | 新增（漏改） | GUI 面板         |
| 27  | README.md:3, 13 + x.progress.md:4                          | 6    | 文档版本滞后：README 徽章 0.4.7.2、x.progress"当前版本 0.4.7.0" vs base.json 0.4.7.3                                        | 同步                                                        | 新增         | 文档             |
| 28  | tests/                                                     | 10   | T004 新功能（动画/tooltip/快捷键）仅探针验证，无沉淀断言                                                                    | 探针断言子进程化沉淀                                        | 新增         | 测试             |

### 二、参考级观察项

> 已归拢（2026-09-13）：本轮 15 条观察项经逐一裁决——3 条热修复（int(rate\*10) 写法）、7 条永久豁免、2 条条件豁免、3 条被后续重构消解/并入其他条目，全部条目见「审计观察项豁免定案清单」，本节原文删除。

### 三、亮点

- 零硬编码兑现度高：base.json 21 键、ui.json 23 键逐一核对无死键、无读取不存在键；版本字符串零硬编码
- T001.1 农历缓存键设计正确（细于全部下游依赖，无脏命中）；T004 信号链无双发、动画生命周期管理正确
- SSRF 校验链健壮：userinfo/IPv6 绕过技巧被 urlsplit 化解，URL 由已校验 float 拼接无注入面
- 测试断言质量良好（56 用例无恒真断言）；pathlib/顶层 import/# 注释体系/文件尾说明区整体合规

---

## 附录 A002：全量代码审计报告（第 2 轮，2026-09-11）

> 范围：main.py + config/ data/ modules/ ui/ utils/ tests/ 全部 45 个 .py/.json 文件全文通读（三路并行子审计 + 主会话高严重度亲核；上轮修复本身为主要审查对象）
> 方式：只读审计，未修改任何代码；豁免定案清单当时为空
> 状态：📌 待修复（FIX002 任务清单见 x.progress.md）

### 零、上轮（A001）修复复核清单

复核方式：全局 grep 关键行 + `git show ec8403f` 逐 hunk 对比 + 子审计运行时探针（节日名 8400+ 天全扫描、闹钟顺延边界、天气异常层级实测）。

| A001 条目                                                                  | 现状                                                                                                                                         | 证据                                       |
| -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| FIX001.1/.2/.3/.4/.8/.9/.10/.12/.13/.17/.18/.19/.20/.21/.22/.24/.25/.26 等 | ✅ 在位且实现正确（探针实证）                                                                                                                | grep + 运行时探针                          |
| FIX001.7 启动脏倍率回退                                                    | ❌ 修复被残留代码击穿：防护构造（main_window.py:46-52）落地，但 72-73 行旧无保护构造仍执行并覆盖——越界持久化倍率仍启动即崩，回退分支成死代码 | 主会话亲核 72-73 行（P1-1）                |
| FIX001.14 天气缺字段判失败                                                 | ⚠️ 修复不完整：只查键存在，null/错型值穿透（P2-2）                                                                                           | weather_service.py:140-144                 |
| P3#5 托盘初始倍率取配置                                                    | ⚠️ 修复不完整：取 default_rate 而非恢复的持久化倍率（P2-3）                                                                                  | system_tray.py:66 + main_window.py:133,161 |
| P3#18 timezones 说明区                                                     | ❌ 已列未修（唯一真遗留）（P3-3）                                                                                                            | data/timezones.py:19                       |
| P3#20 backup_days 双源 / P3#21 static_config                               | ⚠️ 部分修复（P3-2 / P3-1）                                                                                                                   | logger.py:77、static_config.py:26-31       |
| FIX001.5 / FIX001.11 / FIX001.23                                           | ✅ 功能生效，⚠️ 各引入一个轻微副作用（P3-6 / P2-4 / P3-9）                                                                                   | 见修复清单                                 |

### 一、P0-P3 修复清单

#### P1（确定性启动崩溃）

| 文件:行号                                                 | 类型     | 描述                                                                                                                                                                                                                                                                                                                                            | 建议                                                                                                    | 性质          | 影响面                     |
| --------------------------------------------------------- | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------------- | -------------------------- |
| ui/main_window.py:72-73                                   | 1 正确性 | A001 修复残留（三组独立发现，主会话亲核）：FIX001.7 的受保护构造（46-52）落地后，旧无保护构造 `AcceleratedWorld(time_dilation_rate=saved_rate)`（72-73）仍执行并覆盖前者。持久化倍率越界（手改 user_config.json 为 0.5/50.0，类型校验只挡类型不挡取值域）→ 73 行重抛 ValueError 无人捕获 → 启动崩溃；回退分支实为死代码，正常路径也重复构造两次 | 删除 72-73（含注释），仅保留 46-52 防护版；补"越界持久化倍率启动不崩"子进程用例                         | A001 修复残留 | GUI 面板/时间膨胀/配置体系 |
| utils/dataclass_utils.py:46-48 + config/settings.py:71-76 | 1+2      | 合法 JSON 但非 dict 结构穿透：`data.items()` 在 try 外，user_config.json 内容为 `[]`/"x"/123 时 AttributeError 穿透启动崩溃；且 `data is not None` 判定放行 → FIX001.2 的 .bak 转存对这类损坏完全旁路。元素级同型：`"alarms": ["字符串"]` 穿透 tolerant 容错                                                                                    | `dataclass_from_dict` 入口加 isinstance(dict) 判定；`load_config` 对非 dict data 走损坏转存分支；补用例 | 新增          | 配置体系/跨模块            |

#### P2

| #   | 文件:行号                                            | 类型 | 描述                                                                                                                                                                                                      | 建议                                                                      | 性质                          | 影响面                    |
| --- | ---------------------------------------------------- | ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- | ----------------------------- | ------------------------- |
| 1   | utils/dataclass_utils.py:27-29                       | 2    | NaN/Infinity 穿透类型校验：json.load 默认放行非标准字面量，`"time_dilation_rate": NaN` 载入后区间比较恒 False 不拒 → `int(1000/nan)` 启动崩溃                                                             | float 分支加 `math.isfinite`，或 read_json 用 parse_constant 拒绝         | 新增                          | 配置体系/时间膨胀         |
| 2   | modules/weather_service.py:140-144                   | 2    | null/错型值穿透缺字段校验（FIX001.14 残留）：只查键存在，`temperature_2m: null` 穿透后在格式化层抛 TypeError（被 UI 兜底吞掉但日志误导）                                                                  | 校验键存在 + 值非 None                                                    | A001 修复残留                 | 天气服务                  |
| 3   | modules/weather_service.py:104,159                   | 13   | 读体阶段网络异常逃逸：`response.read()` 中途断开抛 ConnectionResetError/IncompleteRead，不在重试白名单也不在降级 except，穿透到 UI 兜底                                                                   | read 纳入重试范围或 except 元组补充（收窄取舍）                           | 新增                          | 天气服务                  |
| 4   | config/settings.py:25-35 + utils/file_utils.py:57-59 | 2+11 | env 注入配置路径与写入白名单未对齐：注入项目根/临时目录之外的合法路径时保存抛 ValueError 绕过 FIX001.19 降级链直达 Qt 槽；\_backup_corrupted_config copyfile 同样无白名单                                 | save_config 捕获 ValueError 同 OSError 策略返回 False；或注入路径预检回退 | 新增                          | 配置体系                  |
| 5   | utils/file_utils.py:60                               | 8    | 原子写 tmp 文件名固定：双开 GUI/多进程同时保存时同 tmp 文件交错写，原子替换失效                                                                                                                           | tmp 名加 pid 后缀或 mkstemp                                               | 新增                          | 配置体系                  |
| 6   | utils/file_utils.py:71                               | 2    | except OSError 内 `tmp_path.unlink(missing_ok=True)` 自身可抛 PermissionError 逃逸出 write_json，违背"IO 失败返回 False"契约                                                                              | 清理再包一层 try/except OSError                                           | 新增                          | 配置体系                  |
| 7   | tests/test_gui_features.py:203-210                   | 12   | 动画断言时间依赖，约 02:10 后整套 GUI 用例必失败：前置 check 把倍率设为 6.0，进度条已被 tick 驱动到实时加速小时（=当日秒数/600），断言 `start < 13` 仅当地时刻早于约 02:00 成立——当前全绿纯属提交时间巧合 | 断言改方向性收敛或 check 前把倍率置 1.0                                   | 新增                          | 测试                      |
| 8   | ui/system_tray.py:66 + ui/main_window.py:133,161     | 1+6  | 托盘菜单初始倍率显示错值：rate_action 取 default_rate，而主窗口加载的持久化倍率从不传给托盘——持久化 10.0 时菜单显示 2.0x 与悬停文本自相矛盾                                                               | **init** 托盘创建后补 `tray.update_rate(...)`                             | A001 修复残留                 | 托盘与音频                |
| 9   | ui/main_window.py:307-311                            | 1    | `--theme light` 在持久化深色下被静默忽略：apply_startup_args 只有 dark 分支（FIX001.11 持久化后语义缺口显形）                                                                                             | 补 `elif theme == "light":` 分支                                          | 新增（FIX001.11 副作用）      | GUI 面板/主流程编排(main) |
| 10  | tests/test_rate_presets.py:38                        | 12   | 预设子进程每次运行发起真实天气请求：未打桩 get_weather_by_city，联网时引入最长约 33s 尾延迟与网络依赖                                                                                                     | 照抄 gui_features 的天气打桩                                              | 新增（FIX001.5 副作用未适配） | 测试                      |
| 11  | tests/test_gui_features.py:146,167-168               | 12   | 打桩泄漏无还原：tray.show_notification 实例替换、mw.set_setting 模块替换、匿名 lambda 信号连接三处无 try/finally（同脚本 save_config 桩有还原，标准不一）                                                 | 三处补 try/finally 还原                                                   | 新增                          | 测试                      |

#### P3（低）

| #   | 文件:行号                                | 类型 | 描述                                                                                                                                   | 建议                                           | 性质                     |
| --- | ---------------------------------------- | ---- | -------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------- | ------------------------ |
| 1   | config/static/static_config.py:26-31     | 13+6 | A001 P3-21 修复不完整：映射表缺 base/ui 键仍 KeyError、值为非串抛 TypeError、分类内容非 dict 放行                                      | 循环后显式校验键集与 dict 类型                 | A001 修复残留            |
| 2   | utils/logger.py:77 + main.py:18          | 12   | A001 P3-20 部分修复：backup_days=7 与 base.json 仍双源；log_level 兜底 "INFO" 与 \_DEFAULT_LEVEL 同值双写                              | 默认值单源于 base.json 并注释声明              | A001 修复残留            |
| 3   | data/timezones.py:19                     | 6    | A001 P3#18 已列未修：说明区仍写"供 ui/main_window.py 使用"，实际消费方 world_clock_panel                                               | 更新                                           | 遗留                     |
| 4   | utils/logger.py:31-34,47                 | 4    | 日志文件名模式两处重复拼装（emit 未复用带副作用的 \_today_path）                                                                       | 拆无副作用 \_path_for(day) 共用                | 新增                     |
| 5   | config/settings.py:98                    | 6    | get_setting 注释写"AppConfig"，类名实为 UserConfig                                                                                     | 改正                                           | 新增                     |
| 6   | config/settings.py:71-86                 | 13+9 | 损坏文件未修复期间每次 load_config 重复转存+告警（启动约 6-7 次）无节流                                                                | 模块级标志首次后置位                           | 新增                     |
| 7   | modules/alarm_service.py:86-93           | 2    | repeat_days 规范化口径不一：[True]→[1] 布尔穿透、[1.7]→[1] 截断而 ["1.5"]→[] 剔除（闹钟静默翻转为一次性）                              | 元素层排除 bool、小数统一剔除                  | 新增                     |
| 8   | modules/alarm_service.py:67-69           | 11   | SUPPORTED_AUDIO_FORMATS 是 Qt 文件对话框过滤器串（;; 语法），UI 展示配置置于业务层                                                     | 迁 ui 层或注明                                 | 新增                     |
| 9   | ui/panels/weather_panel.py:153-156       | 9    | 列表外城市 addItem 后当次会话永久残留下拉框                                                                                            | 可接受或标记临时项                             | 新增（FIX001.23 副作用） |
| 10  | ui/main_window.py:87,107 + weather_panel | 9    | 启动期天气双请求（FIX001.5 副作用）：init 首查 default_city + set_city 联动查询，非默认 last_city 时第一次结果被丢弃，多打一次真实 API | set_city 先设 current_city 再首查/构造参数注入 | 新增                     |
| 11  | tests/test_rate_presets.py:45            | 11   | 子进程脚本调用私有方法 `window._flush_pending_rate()`（\_ 前缀约定外部不调用）                                                         | 提供公开 flush 或等待事件循环                  | 新增                     |

### 二、参考级观察项

> 已归拢（2026-09-13）：本轮 10 条观察项经逐一裁决——1 条探针证伪（QAudioOutput GC）、1 条已被后续重构消解（占位符格式）、5 条永久豁免、3 条条件豁免，全部条目见「审计观察项豁免定案清单」，本节原文删除。

### 三、亮点

- 三组独立交叉验证锁定同一条 P1 残留（回归复核机制有效性的直接证明）；A001 的 22/27 子任务修复实证完全在位
- 节日映射经 8400+ 天全量扫描验证与库枚举精确匹配；gaierror/URLError 异常层级、SSRF ValueError 穿透路径、闹钟顺延全部边界经运行时探针实证
- 配置键卫生保持满分：base.json 26 键、ui.json 25 键零死键零缺失；文档版本五处（README/x.progress/m.milestone/AGENTS/base.json）全部一致
- 上轮两个疑点经探针证伪（QAudioOutput GC、--version 副作用），避免无效修复

---

## UI 2.0 迭代方案（PL001–PL004，2026-09-11 立项）

> 决策（用户拍板）：①路线 A——PyQt-Fluent-Widgets 整体重写；②跟随系统深浅色；③经典 QSS 皮肤不保留（新系统新皮肤，themes.py 管线退役）；④直接立项，不做打包验证前置
> 基线：`ui1-final` 标签（V0.4.7.5）为经典 UI 技术收官存档
> 执行清单：三个 PL 的细致 todo 见 x.progress.md 对应任务组
> 状态：PL001 架构解耦 ✅（2026-09-11：interface/ 契约落地、ui/ 后端 import 清零、无 Qt 场景接口测试独立通过、软件实测运行）；PL002 Fluent 重写 ✅（2026-09-11：PyQt-Fluent-Widgets 1.11.3 落地、三态主题 auto 跟随系统、QSS 管线退役、全量回归 131 用例绿，视觉走查定案）；PL003 视觉迭代 ✅（2026-09-11：六导航页拆分、设置页主题选择器、Acrylic 背板 DWM 读回=3、英雄区重构、全量回归 131 用例绿，材质肉眼验收待用户确认）；PL004 收口 ✅（2026-09-11：设计 tokens 收编、动效审计、退出崩溃 os.\_exit 定案规避、文档同步、版本定版 **0.5.0.0**，终验走查待用户确认）

### 架构定案：后端 / 接口 / UI 三大块

```
AccelWorld/
├── modules/ config/ utils/ data/   【后端】业务核心（不 import ui；稳定层）
├── interface/                       【接口】前后端唯一契约（新建，无 PyQt6 依赖）
│   ├── app_interface.py             AppInterface：UI 唯一的后端访问入口
│   └── types.py                     DTO 转出（TimeInfo/WeatherData/Alarm/PresetSound/UiPreferences）
└── ui/                              【UI】Fluent 重写（可独立替换）
    ├── panels/                      面板 = 纯展示（渲染数据 + 发用户动作，零计算零后端 import）
    ├── tools/                       UI 层运算（展示格式化/解析/进度换算）
    └── ...                          dialogs/tray/audio_player/themes(PL002 退役)
```

### 四条铁律

1. 面板零逻辑：运算一律在 `ui/tools/`（展示格式化/解析/进度换算）；业务运算仍归后端 modules
2. UI 不 import 后端：`modules/config/data` 的直接 import 在 ui/ 下清零（含 tools）；DTO 经 `interface.types` 转出
3. 接口双向：UI→接口（查询/动作）；后端事件（时钟 tick/闹钟触发/天气回包）由 UI 定时器经接口**拉取**（接口保持同步、无 Qt 依赖，线程编排留在 UI 层）
4. 解耦验收（软化版）：后端 + 接口的 pytest 不依赖 PyQt6 可运行；UI 层可整体替换而不改接口与后端

### 契约清单（AppInterface 方法，PL001 落地）

| 域   | 方法                                                                                                                                                            | 后端实现                     |
| ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| 时钟 | get_time_info() / get_tick_interval_ms() / get_version()                                                                                                        | AcceleratedWorld / base.json |
| 倍率 | get_rate() / get_rate_bounds() / get_rate_presets() / apply_rate(rate)（校验+重建+持久化内聚）                                                                  | AcceleratedWorld + settings  |
| 天气 | get_city_names() / fetch_weather(city) / get_weather_refresh_interval_ms() / format_weather_display(city, weather)                                              | cities / weather_service     |
| 闹钟 | AlarmManager 所有权迁入接口：load_alarm_dicts() / save_alarm_dicts(list) / check_alarms(now) / get_max_alarms()                                                 | settings + AlarmManager      |
| 时区 | get_timezone_options()                                                                                                                                          | data.timezones               |
| 配置 | get_ui_preferences() -> UiPreferences(theme/last_city/last_timezone/countdown_target)；save_theme / save_last_city / save_last_timezone / save_countdown_target | settings                     |
| 几何 | load_window_geometry() / save_window_geometry(bytes)                                                                                                            | settings                     |

### 迁移要点

- UI 现存 22 处后端 import（main.py 2 处 + 12 个 UI 文件）为 PL001 收编清单，逐文件清零
- AlarmManager 所有权从 alarm_panel（UI 层持业务状态）迁入接口
- `config/settings.py` 读写归后端；UI 需要的配置经 get*ui_preferences()/save*\* 暴露，UI 不直接 import settings
- main.py 留根目录：装配 AppInterface → 装配 UI（注入）→ 进事件循环/CLI 分发，不含业务
- PL002 跟随系统深浅色：qfw Theme.AUTO；主题偏好取值扩为 auto/light/dark（旧 light/dark 兼容），经 save_theme 持久化
- PL002 退役清单：themes.py、LIGHT/DARK_THEME 常量、ui.json 颜色键转主题色映射（键保留换用途）

### 视觉迭代定案（PL003，2026-09-11 拍板）

> 用户四点拍板：①侧栏拆页取方案 A（五页 + 设置置底）；②毛玻璃只做 Acrylic 完全版（不做 Mica）；③主题控制搬入设置页（三段选择器）；④原 PL003 收口六项顺延改编为 PL004，视觉迭代即 PL003 先行

设计原则：**时间即主角**，系统材质做背景，卡片只承载内容，控制在手边；把大胆留给时钟英雄区，其余克制。

```
侧栏          页面内容
🏠 时钟      → 加速时间（绝对主角，等宽数字防走字抖动）+ 标准时间对照（次要小字）
               + 膨胀百分比大数字 + 日期/农历 + 倍率滑杆/预设紧凑组/应用
⏱ 倒计时    → 目标设置 + 大字剩余
🌐 世界时钟  → 时区下拉 + 世界时间
☁️ 天气      → 城市下拉 + 当前天气
⏰ 闹钟      → 闹钟列表 + 添加
⚙️ 设置      → 主题三段选择器（跟随系统/浅色/深色）+ 关于（版本号）   [侧栏置底]
```

Acrylic 技术要点：

- 底座：qfw FluentWindow 透明机制 + ctypes DwmSetWindowAttribute（DWMWA_SYSTEMBACKDROP_TYPE=38，值 3=TRANSIENTWINDOW），HWND 取 window.winId()，调用置于 show 后
- 只做 Acrylic（用户定案，不做 Mica）；不支持环境窄捕获静默降级纯色
- 已知特性：DWM 材质不进截图/录屏，验收以真机肉眼为准；失焦时系统可能短暂收材质（Windows 可读性保护）

现代化清单（随本组落地，动效不加新）：英雄区强化（加速时间绝对主角，等宽数字缺失则固定宽度右对齐）/ 预设按钮收身（去全宽拉伸）/ 字体层级规整（字号数值归 PL004 tokens）/ 图标全 FluentIcon（天气 emoji 保留个性）/ 主题 emoji 按钮随搬家退役

### 四阶段概要与版本策略

| 阶段                            | 目标                                                                                      | 出口标准                                                                                             |
| ------------------------------- | ----------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| PL001 架构解耦                  | interface/ 契约落地、面板纯展示化、ui/tools/ 抽取（视觉不动，仍为 ui1 外观）              | ui/ 目录后端 import 清零；tests/test_interface.py 无 Qt 全绿；GUI 子进程用例全过；手动启动功能无回归 |
| PL002 UI 2.0 重写               | Fluent Widgets 重写全部面板/对话框/托盘 + 跟随系统深浅色 + QSS 管线退役                   | 全量回归绿；GUI 子进程用例适配后全过；用户视觉验收（涉及截图时切多模态核对）                         |
| PL003 视觉迭代                  | 侧栏多页拆分（方案 A）+ Acrylic 背板 + 主题控制入设置页 + 英雄区强化与组件现代化          | ui/ 后端 import 与样式表持续清零；全量回归绿；DWM 材质与多页观感经用户真机验收                       |
| PL004 落地打磨（原 PL003 顺延） | 设计 tokens、动效一致性、崩溃复查、文档同步、版本收口（0.5.0.0 目标，在多页新形态上执行） | 全量回归绿；手动验收走查清单通过；版本策略经用户定案                                                 |

风险记录：PL002 打包（PyInstaller + qfw 资源）未做前置验证（用户决策跳过）——若需要分发，届时在 PL004 或独立任务中补验证。

---

## 「时之砂」UI 打磨方案（PL005–PL007，2026-09-12 立项）

> 依据：《UI 打磨意见书》（`.temp/design/UI打磨意见书.md`，gitignored 仅本地；六页现状截图 `design/current/`、六张设计图与 HTML 源 `design/mockups/`，可改 token 重渲染）
> 决策（用户拍板，2026-09-12）：①accent 定鎏金 `#E4B36A`（弃 Material 绿，膨胀时间=金色、标准时间=天青 `#7FB4E8`）；②仪表数字字体 Bahnschrift（Win10/11 自带零依赖，雅黑兜底）；③世界时钟矩阵化（多城常驻，新增 world_pins 配置键）；④进度改环形表盘（qfw ProgressRing，零新依赖）；⑤PL006 材质落地按"闹钟+设置试点→推广全六页"两步走
> 传承约束：Acrylic 完全版只做一个（backdrop.py 定案不动）；y.problems#6 的 os.\_exit 缓解不动；零硬编码原则只扩 token 不破坏；动效克制（延续单源配置约定）
> 执行清单：三个 PL 的细致 todo 见 x.progress.md 对应任务组
> 状态：PL005 视觉快赢 ✅（2026-09-12：回显缺陷修复、hint 移除、scale 六级尺度、六页顶锚、导航常开 160（singleShot show 后触发，pre-show 调用污染 qfw 状态机已探针定案）、反向验收 5/5、全量回归 131 用例绿、版本 **0.5.0.1**）；PL006 玻璃材质 ✅（2026-09-12：token 三节+鎏金配色、GlassCard 双路径组件（offscreen 栅格器缺陷探针定案）、窗内光场、胶囊化、对比度 16.1/20.3:1、Acrylic 类型 3 双保险保持、全量回归 131 用例绿、版本 **0.5.1.0**）；PL007 仪表化 ✅（2026-09-12：环形表盘+农历 chips、世界时钟 4×2 矩阵（world_pins 配置链）、倒计时居中仪表+常用目标、天气卡结构化直填；节气 chips 与小时级预报依赖后端扩展顺延；反向验收+毒化两批全过、全量回归 131 用例绿、版本 **0.5.2.0**，「时之砂」三期收官）；T005 真机观感返工 ✅（2026-09-12 用户走查反馈：光晕恢复真渐变/光场降不透明度恢复磨砂/去投影效果与 DPR 渲染根除圆角毛刺；定案"视觉不得向测试妥协"入 AGENTS；版本 **0.5.2.1**）

### 设计理念：Liquid Glass 转译（苹果 WWDC25 材质体系）

- 概念「时之砂」：**鎏金 = 被拉长的时间**（加速时间/主操作），**天青 = 标准时间**（对照系/世界时钟）；夜空光场（深 `#0D1322→#090D16`）与晨光光场（浅 `#E7EEF7→#F2ECDC`）双主题自适应；农历/节气/月相/财神为表盘刻度（chips 化）
- 三层材质模型：L0 光场（DWM Acrylic 真玻璃打底 + 窗内低饱和渐变与双晕）→ L1 内容玻璃卡（tint 对角渐变 + 顶部 1px 高光描边 + 柔投影，纯 QPainter 光学近似）→ L2 胶囊控件浮于其上
- 通透三级来源（重要边界）：渲染图级（blur 需背后有丰富内容可采样）/ 真机窗级（Acrylic 实时模糊壁纸，已启用但被实底卡片遮挡——真机做薄卡片后会比渲染图更透；DWM 材质永不进截图）/ 卡片级真模糊（抓快照+缓存成本高，仅 hero 可选、默认不做顺延）
- 可读性地板：正文对比度 ≥7:1、辅助 ≥4.5:1（iOS 26 透明过量遭回调的前车之鉴），PL006.06 程序化断言，不达标回调 tint 密度

### 三阶段概要与版本策略

| 阶段           | 目标                                                                                                                    | 版本     | 出口标准                                                           |
| -------------- | ----------------------------------------------------------------------------------------------------------------------- | -------- | ------------------------------------------------------------------ |
| PL005 视觉快赢 | 倍率回显缺陷修复（意见书 G4）、常驻校验文案移除（G5）、类型尺度六级收编、六页构图统一顶锚、导航展开（API 可行性先行）   | V0.5.0.1 | 全量回归绿；offscreen 六页抓图对照存档；rg 硬编码字号清零          |
| PL006 玻璃材质 | ui.json 扩 field/glass/radius 三节 + font_family_digits、GlassCard 纯 QPainter 组件、窗内光场层、控件胶囊化、对比度验收 | V0.5.1.0 | 试点→推广完成；对比度达标记录数值；毒化探针复跑过；DWM 读回=3 保持 |
| PL007 仪表化   | 环形进度 + 农历 chips 行、世界时钟 4×2 矩阵（world_pins）、倒计时居中大仪表 + 常用目标、天气卡视觉化                    | V0.5.2.0 | 全量回归绿；拉起程序用户走查清单逐项确认                           |

风险与顺延项：天气小时级预报依赖后端 WeatherData 扩展（本轮不做，已标注）；卡片级真模糊默认不做；导航展开若 qfw 1.11.3 无对应 API 则降级保留现状并记录；hero 数字 label 禁挂模糊/阴影（100ms 重绘脏区红线）。

---

## 附录 A003：全量代码审计报告（第 3 轮，2026-09-13）

> 范围：main.py + config/ data/ modules/ ui/ utils/ interface/ tests/ 全部 55 个 .py/.json 全文通读（三路并行子审计 + 主会话亲核裁决；**interface/ 层为 2026-09-11 新增，本轮首次纳入审计范围**）
> 方式：只读审计，未修改任何代码；上轮修复提交 `ca6bfbb`，审计时 HEAD `0961883`（V0.5.3.1）
> 状态：📌 待修复（FIX003 任务清单见 x.progress.md）

### 零、上轮（A002）修复复核清单

复核方式：主会话全局 grep 关键行 + 三路子审计 `git show ca6bfbb` 逐 hunk 对比 + 探针实证（OverflowError 实测、春节 chip 解包实测、PyQt6 excepthook 行为对比、qfw 1.11.3 源码逐项核对）。

| A002 条目                                                                                             | 现状                                                                                         | 证据                                                                                                         |
| ----------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| P1-1 旧构造残留 / P1-2 非 dict 穿透                                                                   | ✅ 在位                                                                                      | grep 零命中；dataclass_utils.py:51-56                                                                        |
| P2-1 NaN isfinite                                                                                     | ⚠️ 本体在位但引入回归：超大 int 触发 OverflowError 穿透 try 块与 tolerant 容错（→ 一、P0-2） | dataclass_utils.py:34,58-63（实机验证）                                                                      |
| P2-2 天气 null 校验 / P2-3 read 异常 / P3-7 repeat_days / P3-8 音频格式迁移                           | ✅ 在位；data/ modules/ 自修复提交后零改动                                                   | weather_service.py:159-171、:65-71；alarm_service.py:87-90                                                   |
| P2-4 env 路径对齐                                                                                     | ⚠️ save 侧在位，转存路径漏改绕过白名单（→ 一、P1-7）                                         | settings.py:104 vs :89-96                                                                                    |
| P2-5 tmp pid / P2-6 unlink 嵌套 try                                                                   | ✅ 在位                                                                                      | file_utils.py:61,72-76                                                                                       |
| P2-7 动画断言 / P2-8 托盘倍率 / P2-9 theme light / P2-10 预设打桩 / P2-11 打桩泄漏                    | ✅ 全部在位（P2-9 以 `_THEME_SWITCH` 三态映射新形态落地）                                    | test_gui_features.py:345-378；main_window.py:44-48,182,299,432-434                                           |
| P3-1 键集校验 / P3-2 默认值单源 / P3-3 timezones 说明 / P3-4 日志路径复用 / P3-5 注释 / P3-6 转存节流 | ✅ 在位；P3-2 有一处漏改：main.py:21 兜底字面量仍双源（→ 一、P2-3）                          | static_config.py:26-36；main.py:21；logger.py:19                                                             |
| P3-7 ~ P3-11（repeat_days / 音频格式 / 天气下拉 / 天气双请求 / 私有调用）                             | ✅ 在位                                                                                      | alarm_service.py:87；alarm_dialog.py:25；weather_panel.py:82；main_window.py:100；test_rate_presets.py:48-53 |

**结论：A002 24 项修复 23 项在位，1 项引入回归（isfinite OverflowError）+ 1 项部分漏改（转存白名单）+ 1 处漏改（log_level 双源）**，均入本轮清单。

### 一、P 级修复清单（按严重度）

#### P0（确定性崩溃/功能失效，均有实证）

| 文件:行号                                                               | 类型 | 描述                                                                                                                                                                                    | 建议                                                                          | 性质                           | 影响面            |
| ----------------------------------------------------------------------- | ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- | ------------------------------ | ----------------- |
| ui/panels/countdown_panel.py:204 + config/static/base.json:22           | 1    | 常用目标"春节"chip 配置全日期 `2027-02-06`，解析器只支持 `MM-DD` → 三段解包 ValueError，点击春节确定性失效（探针实证；PyQt6 默认钩子下为 qFatal 硬崩）                                  | 解析器支持 3 段格式（含年份，已过顺延次年）或装载时校验拒载；两端契约同步收敛 | 新增（V0.5.2.0 引入）          | GUI 面板/配置体系 |
| utils/dataclass_utils.py:34（配合 :58-63）                              | 1+2  | `math.isfinite` 对超 float 范围的 int（如 400 位整数字面量）抛 OverflowError，且在字典推导内位于 try 之外、tolerant 模式也不兜底 → 手改配置超大数启动即崩（实机验证）                   | int/float 分流校验或推导纳入 try 补捕 OverflowError；补测试                   | 新增（ca6bfbb 修复引入回归）   | 配置体系/时间膨胀 |
| config/settings.py（UserConfig）+ ui/panels/world_clock_panel.py:35,101 | 2    | `world_pins` 元素零校验（UserConfig 无 `__post_init__`）：手改 `[1]` 穿透 → 世界时钟 `_city_name(1)` 调 `iana.rsplit` AttributeError 构造期崩溃（主会话亲核，裁决子审计"已有兜底"误判） | UserConfig 加 `__post_init__` 剔除非串元素（对齐 repeat_days 模式）           | 新增（A002 P1-2 同族未覆盖面） | 配置体系/GUI 面板 |

#### P1（确定性显示错值/防御缺口）

| #   | 文件:行号                                                           | 类型 | 描述                                                                                                                                                                                    | 建议                                                                             | 性质           | 影响面                |
| --- | ------------------------------------------------------------------- | ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- | -------------- | --------------------- |
| 1   | modules/time_dilation.py:66,122 vs :133,137-138                     | 1    | 一天总长双口径：钟面回绕用 `int(24*rate)`、剩余/日长用浮点 `24.0*rate` → rate=1.1 时钟面 26 点回绕而"一天小时数"显示 26.40、环形进度 96%→0% 跳变永不填满（确定性复现）                  | 三处统一口径                                                                     | 新增           | 时间膨胀/GUI 面板/CLI |
| 2   | modules/chinese_calendar.py:188-201 + ui/panels/date_panel.py:80-87 | 1+11 | 农历串拼接顺序把"节气/公历节日"插在"月相"与"财神"标记之间，date_panel 反解析被污染 → 每年 30+ 天（如 09-23 秋分）月相 chip 确定性显示"望月 节气：白露…拜"                               | 根治：农历字段走 interface.types 结构化 DTO；最小改：节气/节日段移到"月相："之前 | 新增           | 农历日历/GUI 面板     |
| 3   | modules/weather_service.py:192-206 + interface/app_interface.py     | 11+5 | 手动刷新与自动刷新共用 30 分钟缓存且全仓无缓存失效入口：TTL 内点刷新为确定性 no-op；`clear_weather_cache` 生产零调用                                                                    | interface 暴露 `fetch_weather(city, force=True)` 或删除该函数                    | 新增           | 天气服务              |
| 4   | modules/alarm_service.py:232-238                                    | 2+11 | replace_alarm 绕过 add_alarm 的同时间同标签去重与上限校验，可制造 add 路径必然拒绝的重复条目                                                                                            | replace 复用去重检查（排除自身 id）                                              | 新增           | 闹钟服务              |
| 5   | modules/alarm_service.py:80                                         | 2    | created_at 类型非法被过滤后由 default_factory 重建为载入时刻 → 一次性闹钟"复活"                                                                                                         | 语义必填字段非法时该条目整体拒绝                                                 | 新增           | 闹钟服务/配置体系     |
| 6   | requirements.txt（chinese-calendar）                                | 12   | 数据实际覆盖至 2026-12-31（子审计"截止 2026-10-07"系把最后一条节假日误读为数据边界，已探针实测纠正）；**2026 年末需升级依赖获取 2027 年数据**，到期后法定节日名优雅降级停止显示（不崩） | 升级 chinese-calendar 并回归节日表                                               | 新增           | 农历日历              |
| 7   | config/settings.py:89-96                                            | 2+7  | 损坏转存 copyfile 绕过写白名单：env 注入项目外路径时在白名单外落盘 .bak                                                                                                                 | 注入路径非项目内时跳过转存仅告警                                                 | A002 P2-4 遗留 | 配置体系              |

#### P2/P3（配置卫生/清理/规范）

| #   | 文件:行号                                                                                                                                               | 级别 | 类型 | 描述                                                                                                                                                                                                                                                                                      | 性质                       |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------- |
| 1   | config/static/ui.json + base.json                                                                                                                       | P2   | 3+12 | ui.json 死键约 18 处（scale.body/caption；layout.rate*entry_width/confirm_button_size/preset_button_size/world_combo_width/dialog_form_spacing/dialog_repeat_spacing；colors 四键；glass 双主题 fill_to/highlight/border；dialog*\* 两键应接线保留）；base.json `rate_presets` 成间接死键 | 新增（0961883 减法轮回归） |
| 2   | main.py:21                                                                                                                                              | P2   | 12   | `base.get("log_level", "INFO")` 兜底字面量与 base.json 双源（FIX002.14 漏改）                                                                                                                                                                                                             | A002 P3-2 遗留             |
| 3   | interface/app_interface.py:88-93,124-126,201-212                                                                                                        | P3   | 5    | 三个契约方法生产零调用：get_rate_presets / format_weather_display（连带 format_weather_info import）/ get_system_theme_hint（连带 win import 与注册表常量）                                                                                                                               | 新增                       |
| 4   | ui/glass_card.py:11,53 + ui/panels/clock_panel.py:18                                                                                                    | P3   | 6    | QRadialGradient 同语句重复 import；`_noise_tile` 函数内 `import random`（延迟 import 明令不豁免）；clock_panel 跨模块 import 私有名 `_with_alpha`                                                                                                                                         | 遗留+新增                  |
| 5   | ui/panels/alarm_panel.py:223,29-30 + weather_panel.py:213 + main_window.py:471 + tests/test_gui_features.py:69                                          | P3   | 6    | 四处说明区/注释失实（token 已收编未更新 / format_weather_display 已弃未改 / \_make_page 签名不符 / "2 窗"实为 3 窗——后者承载防硬崩上限语境）；alarm_panel 类定义前仅一空行                                                                                                                | 新增                       |
| 6   | README.md:3 + x.progress.md:4                                                                                                                           | P3   | 6    | 版本徽章/"当前版本"仍 0.5.3.0，滞后 base.json 0.5.3.1（A001 P3#27 同类复发）                                                                                                                                                                                                              | 新增（回归）               |
| 7   | modules/time_dilation.py:43-46 + modules/chinese_calendar.py:127-130 + data/cities.py:28 + data/weather_codes.py:10 + ui/panels/world_clock_panel.py:39 | P3   | 5+6  | 后端清理批次：custom_second 零调用、getCurrentJieQi 无效回落、cities 说明区漏 interface 消费方、weather_codes english 字段零读取、`dict[str, Any]` 未导入 Any                                                                                                                             | 新增                       |
| 8   | tests/test_gui_features.py:80,100,370,410-441 + tests/test_rate_presets.py:62                                                                           | P3   | 11   | 子进程脚本多处访问 `_` 前缀私有成员（与 A002 P3-11 同性质）                                                                                                                                                                                                                               | 新增                       |

### 二、参考级观察项

> 已归拢（2026-09-13）：本轮 18 条观察项经逐一裁决——1 条已消除（glass_card origin 提前定义）、3 条热修复/登记（chips 防护、from_index 越界回退、春节数据时效入 y.problems#8）、8 条永久豁免、5 条条件豁免、1 条由 GL 返工定案（\_posToValue 保留），全部条目见「审计观察项豁免定案清单」，本节原文删除。

### 三、亮点

- A002 24 项修复经三路独立复核全部在位，并抓获 1 处修复引入回归（isfinite OverflowError）——回归复核机制再次证明有效
- 三组独立审计对同一 P0（春节 chip）形成"代码推理 + 探针实证 + excepthook 行为对比"的完整证据链
- 胶囊滑杆整轮重写经 qfw 1.11.3 源码逐项核对（信号重接/属性转发/覆写派发）成立，无残留无悬挂
- UI 2.0 四铁律 rg 扫描零违反；配置键反查"代码读取的键全部存在"
- HOLIDAY_TRANSLATION 与 chinese-calendar 库枚举全量匹配；依赖数据时效已实测（1.11.0 覆盖至 2026-12-31，年末升级 2027 数据）

---

## 附录 A004：全量代码审计报告（第 4 轮，2026-09-13）

> 范围：63 个 .py + JSON 全文（三路并行子审计 + 主会话亲核裁决）；审计基线 HEAD `3bf9603`（V0.5.6.0），重点为 A003 后新增的 GL 渲染链路约 1000 行（提交 e8c3ced/3bf9603，首次被审计）
> 方式：只读审计，未修改任何代码
> 状态：📌 待修复（FIX004 任务清单见 x.progress.md）

### 零、上轮（A003 / FIX003）修复复核清单

主会话全局 grep + 三路子审计 `git show dd16497` 逐 hunk 对比。

| A003 条目                                                                               | 现状                                                                                                                                           | 证据                                                                                           |
| --------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| P0-1 春节三段解析 / P0-3 world_pins                                                     | ✅ 在位                                                                                                                                        | countdown_panel.py:205-213；settings.py:62-65                                                  |
| P0-2 超大 int isfinite                                                                  | ⚠️ dataclass 层在位但**崩溃链位移**：app_interface.py:43 `float(saved_rate)` 抛 OverflowError 穿透 except(TypeError, ValueError)（→ 一、P1-2） | dataclass_utils.py:34-36；app_interface.py:43-44                                               |
| P1-1 日长口径 / P1-3 天气 force / P1-4 replace 去重 / P1-5 created_at / P1-7 转存白名单 | ✅ 在位                                                                                                                                        | time_dilation.py:62,128；app_interface.py:110-115；alarm_service.py:239,156；settings.py:97-99 |
| P2-1 死键 / P2-3 log_level / P3 各批次                                                  | ✅ 在位；P2-1 有残留死键 rate_presets（→ P2-6）、interface 说明区漏改（→ P3-6）                                                                | main.py:22；base.json:6；app_interface.py:234,238-239                                          |
| A003 观察项 glass_card origin 条件绑定                                                  | ✅ 已消除                                                                                                                                      | glass_card.py:350 提前定义                                                                     |

**结论：十八项修复 17 项完好在位，1 项位移未消除（升格本轮 P1-2）。**

### 一、P 级修复清单（按严重度）

#### P1（确定性缺陷，均有代码实证）

| #   | 文件:行号                                                                             | 类型  | 描述                                                                                                                                                                                                                                                                                                                                       | 建议                                                                                 | 性质                           | 影响面               |
| --- | ------------------------------------------------------------------------------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------ | ------------------------------ | -------------------- |
| 1   | ui/glass_card.py（全类）+ ui/gl/glass_scene.py:33-35 + ui/panels/alarm_panel.py:78-85 | 1+5+9 | GL 模式 GlassCard 销毁不注销场景 → 幽灵玻璃面累积：全仓零调用 SCENE.unregister；闹钟页每次 refresh_list（开关/增删/编辑）clear() 销毁行卡重建，旧 GlassSurface 以旧 rect、visible=True 残留每帧绘制；闹钟上限 10 + 药丸 6 = 16 恰满 \_MAX_SURFACES，一次刷新即超限截断——幽灵面保留、新行卡反被剔除渲染（gl_enabled 默认 true，确定性复现） | GlassCard 接销毁生命周期调 SCENE.unregister（destroyed 信号或宿主清理钩子）          | 新增（PL009 引入注册未接销毁） | GL 模式闹钟页/动态卡 |
| 2   | interface/app_interface.py:43（except :44）                                           | 1+2   | 超大 int 崩溃链位移未消除：float(saved_rate) 抛 OverflowError 穿透 except (TypeError, ValueError) → 手改 user_config 即 GUI 启动确定性崩溃（子审计实证）                                                                                                                                                                                   | except 补 OverflowError + 更正 tests/test_settings.py:200-204 失实断言并补接口层用例 | 新增（dd16497 修复不完整）     | GUI 启动/配置体系    |
| 3   | modules/chinese_calendar.py:194 + ui/panels/date_panel.py:15-16,80-87                 | 1+11  | 月相 chip 全年显示"蛾眉新月 拜"：modules 拼接"月相：X 拜财神：Y"，date_panel 以"财神："拆分命中"拜财神："内部，月相值捕获尾字"拜"（探针实证每天可见）                                                                                                                                                                                      | modules 侧去"拜"字（最小改）或根治走 LunarInfo 结构化 DTO                            | 遗留（A003 P1-2 修复不彻底）   | 日期页农历 chip      |

#### P2（确定性显示不一致/功能失效）

| #   | 文件:行号                                                | 类型 | 描述                                                                                                                | 建议                                                | 性质             | 影响面        |
| --- | -------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- | ---------------- | ------------- |
| 1   | ui/glass_card.py:291-296                                 | 1    | 世界时钟选中金描边 GL 失效：set_selected 只失效栅格 \_pix；GL 模式 paintEvent 直接 return，场景面 selected 恒 0     | set_selected 在 gl_mode 下写场景面 selected + touch | 新增             | GL 世界时钟页 |
| 2   | ui/panels/glass_nav.py:178-183 + ui/main_window.py:238   | 1    | 药丸初始选中态丢失：装配期 set_current 时药丸未注册，强度无处落；首次注册不回填 \_selected → 启动时时钟药丸无金描边 | \_sync_geometry 注册时回填 selected                 | 新增             | GL 导航       |
| 3   | config/static/base.json:22 + countdown_panel.py:205-213  | 1    | 春节 chip 2027-02-06 过期后确定性错值：顺延逻辑使 2027 年末点击设 2028-02-06，实测 2028 春节为 01-26                | 登记年末数据维护；根治 lunar 库派生                 | 新增（时间门控） | 倒计时面板    |
| 4   | ui/gl/capability.py:39                                   | 1+2  | makeCurrent(...) is not None 恒真（PyQt6 返回 bool）→ 探测层误报可用，靠画布降级兜底                                | bool(ctx.makeCurrent(surface))                      | 新增             | GL 能力探测   |
| 5   | ui/panels/glass_nav.py:18,111 + ui/gl/glass_canvas.py:29 | 1+9  | hover 呼吸实际 ~6.7fps：药丸 33ms touch 但画布 150ms 轮询重绘，帧率错配                                             | 呼吸期缩短轮询或 touch 直连 update                  | 新增             | GL hover 观感 |
| 6   | config/static/base.json:6                                | 12   | rate_presets 死键残留（get_rate_presets 已删）                                                                      | 删除                                                | A003 P2-1 遗留   | 配置体系      |

#### P3（卫生/规范/防御）

| #   | 文件:行号                                                          | 类型  | 描述                                                                                                                   | 性质                       |
| --- | ------------------------------------------------------------------ | ----- | ---------------------------------------------------------------------------------------------------------------------- | -------------------------- |
| 1   | modules/alarm_service.py:138-145                                   | 1     | 过期一次性闹钟（关机跨过触发时刻）永久死条目不清理                                                                     | 新增                       |
| 2   | modules/alarm_service.py:287-299                                   | 2     | from_dict_list 装载不校验 max_alarms 上限（与 add 路径不一致）                                                         | 新增                       |
| 3   | ui/main_window.py:282-289                                          | 2+13  | 窗口 paintEvent 无 try/except（防护矩阵应一致；\_field_pix 赋值 :95 早于首帧，触发路径当前不可达）                     | 新增                       |
| 4   | ui/glass_card.py + ui/panels/glass_nav.py                          | 2+13  | 回调防护矩阵不一致（仅 resize/paint 有 try/except，hide/show/move/enter/leave 无），与 AGENTS 约定口径需统一或定案豁免 | 新增                       |
| 5   | ui/gl/glass_canvas.py:161-165 + shaders.py:50 vs glass_card.py:372 | 1     | 光晕 y 语义双径镜像：栅格 Qt 顶原点 / GL 底原点直传，同一配置键两径观感颠倒                                            | 新增（返工只对齐 GL 单径） |
| 6   | interface/app_interface.py:234,238-239                             | 6     | 说明区引用已删方法、fetch_weather 签名漏 force                                                                         | 新增（dd16497 残留）       |
| 7   | ui/gl/glass_canvas.py:211,216-218 + glass_nav.py:201-202           | 6     | 说明区失实三处（"长度 8"实为 16 / init 签名漏 glass_tokens / \_rail_navigate 已不存在）                                | 新增                       |
| 8   | ui/gl/glass_scene.py:33 + glass_nav.py:183-190                     | 5     | 死代码：unregister 零调用（P1-1 修复后转正）、pill_for_page 零调用                                                     | 新增                       |
| 9   | ui/gl/capability.py:34-41                                          | 2     | 探测未按 PL008 定案校验 GL 版本 ≥2.1                                                                                   | 新增                       |
| 10  | tests/test_gui_features.py:17-67                                   | 10+12 | GL 链路零测试覆盖；子进程未固定 ACCELWORLD_FORCE_NO_GL，回归路径随机器漂移                                             | 新增                       |
| 11  | modules/alarm_service.py:106,117-118                               | 4     | HH:MM 归一化两处重复实现                                                                                               | 新增                       |
| 12  | modules/alarm_service.py:10 + weather_service.py:15                | 6     | 旧式 List/Dict/Optional 注解与全仓风格不一致                                                                           | 遗留（FIX003 未覆盖）      |
| 13  | modules/chinese_calendar.py:144,177-179,209                        | 6     | 注释/说明区失实（数据边界硬编码、"空字段跳过"过时）                                                                    | 新增                       |
| 14  | ui/glass_card.py:13 + glass_nav.py:9-10                            | 6     | import 样式（单行 13 名/连续两行 QtCore）                                                                              | 新增                       |

### 二、参考级观察项

> 已归拢（2026-09-13）：本轮 10 条观察项经逐一裁决——2 条已提升修复（FIX004.9/.10）、2 条热修复（from_index 越界回退、chips 非法日期防护）、1 条登记 y.problems#8（chinese-calendar 年末维护）、4 条永久豁免、1 条条件豁免（r_cap），全部条目见「审计观察项豁免定案清单」，本节原文删除。

### 三、亮点

- ui.json 双向核对零死键零缺键（含 PL009 新增 7 键全部被消费）——零硬编码原则执行良好
- A003 十八项修复 17 项完好，dd16497 修复质量整体过硬
- GlassCanvas uniform 与 GLSL 声明逐一匹配、paintGL/initializeGL 防护完整、GL 装配降级分支对称性全覆盖
- 版本四源一致（base.json = README = x.progress = AGENTS）

---

## UI3.0 进化总纲：GLSL 液态玻璃（2026-09-13 立项，接替「时之砂」）

> 愿景（用户拍板）：整窗液态玻璃——窗口本体是一块大玻璃面板，左侧栏为玻璃药丸按钮组，内容卡片为嵌套玻璃面板（参考 Liquid Glass UI Kit 形态图）；现状整窗仅磨砂 Acrylic + 实底背景，达不到该观感
> 范围界定（换引擎，不换体系）：GLSL 只接管"玻璃光学"渲染层（QPainter 光学近似 → QOpenGLWidget + 片段着色器）；qfw 控件体系、interface 七域分层、六页业务逻辑、ui.json token、鎏金/天青视觉语言全部不动；栅格路径保留为无 GL 环境永久降级（能力探测自动切换）
> 排期：PL008（V0.5.5.0 GL 地基，GL 默认隐藏）→ PL009（V0.5.6.0 铺开）→ PL010（V0.6.0.0 定版）；探针数据仅作建议，**不设止损点，最终以用户真机人工目测为准**（T005 定案延续）
> 打包：不做、不顺延、移出 UI3.0 范围，等全部定性后另行评估
> 调优复盘：滑杆几何与自绘圆弧留边的经验见 t.hint.md 与 AGENTS.md「自绘圆弧留边」

### 渲染架构定案（技术实现细节）

**1. 单画布合成（核心决策）**：整窗只建一个 QOpenGLWidget（`ui/gl/glass_canvas.py` GlassCanvas），lower() 压在所有页面控件底层；六页的 qfw 控件保持现有父子结构、透明底叠在其上。GL 画布负责画全部"玻璃视觉"（一次全屏 pass 画完所有玻璃面），Qt 负责画文字与鼠标命中——规避多 GL 上下文的性能与层序灾难

**2. 两 pass 着色管线**：

- 背景 pass（FBO 离屏）：光场渲染成纹理（夜空 `#0D1322→#090D16` / 晨光 `#E7EEF7→#F2ECDC` 渐变 + 双晕 + 云雾 fbm + 颗粒抖动，配色取 ui.json field 节），尺寸 = 画布 × DPR
- 玻璃 pass（全屏）：片元着色器对场景内每块玻璃面执行四步——①SDF 圆角盒 `sdRoundBox(p, halfSize, r)` 定形 ②折射 = 面板内像素沿 SDF 梯度方向偏移采样**模糊纹理**（偏移 ∝ (1−smoothstep(0, 软边, −d))²，软边宽由 blur 参数映射）③色散 = RGB 三通道各用 1.3/1.0/0.7 缩放的偏移分别采样 ④fresnel rim（|d|∈[0,1.5px] 亮线）+ 顶部镜面高光带 + 颗粒抖动去色带

**3. 玻璃面描述模型**：glass_scene 维护 GlassSurface 列表（rect: QRectF、radius、tint、refraction、blur、elevation），面板在 resizeEvent/moveEvent/showEvent 时把自身几何同步进场景；z 序按 elevation 与注册顺序

**4. 文字与交互**：qfw/Qt 控件保持现有父子结构与布局，透明底叠在画布上方（raise\_），Qt 负责全部文字渲染与鼠标命中；GL 画布鼠标事件穿透

**5. Acrylic 共存**：GL 画布 QSurfaceFormat 申请 alpha 8bit，顶层 WA_TranslucentBackground；探针第一项验证合成正确性——失败走 B 方案（GL 画布自绘背景，放弃桌面透出）

**6. 能力探测与降级**：ui/gl/capability.py 探测 QOpenGLContext create + 版本 ≥2.1 + 非远程桌面会话（GetSystemMetrics SM_REMOTESESSION）→ gl_available；ui.json 增 `gl_enabled` 开关（默认 false，PL009 才开放）；两者与运算决定路径，栅格路径（现 GlassCard `_render_texture` 与 `render_field_pixmap`）原样保留为降级

**7. 光场升级**：夜空/晨光渐变 + 云雾 fbm + 双晕 + 颗粒着色器化（配色继承 ui.json field 节），后续可扩展用户选图模式——折射需要背后有可辨内容，这是观感成立的前提

### 系统边界与实现度（用户提供 4 张参考图）

桌面壁纸无法逐卡弯折（DWM Acrylic 只能整窗模糊），逐卡折射对象 = **窗内光场层**；"贴壁纸"观感 = 整窗 Acrylic 透壁纸 + 卡面 GLSL 高光/轻折射。实现度评估：天气卡贴壁纸 ≈90%（最接近现有路线）/ Pink Sky 折射卡 ≈80%（光场做丰富后窗内全可做）/ Liquid Glass 套件 ≈70%（即目标形态）/ 厚玻璃按钮 ≈60%（色散高光神似，3D 体积感属离线渲染属性）

### PL008：GL 地基——探针、画布、材质管线（V0.5.5.0）

> 交付物（全部新建，不动现有业务代码）：探针脚本 `.temp/probe_pl008_gl.py`（已产出待走查）+ `ui/gl/` 包四文件 + ui.json 增 `gl_enabled` 开关（默认 false）
> 技术要点：

- GlassCanvas(QOpenGLWidget)：initializeGL 编译背景/玻璃两套着色器程序；paintGL 单 pass；静态帧缓存（glass_scene 无 dirty 直接 return）；QTimer 仅动画期启动
- 玻璃着色器核心数学：折射偏移 = SDF 梯度方向 × (1−smoothstep(0, 软边, −d))² × lensStrength（曲率从 0 渐入，无折角）；色散 = 三通道偏移 1.3/1.0/0.7；rim = abs(d)∈[0,1.5px]
- 路径判定矩阵：gl_enabled=False → 栅格（默认）；True 且 gl_available → GL；True 且不可用 → 栅格 + 日志告警
  > 出口标准：①探针样例真机走查用户认可 ②栅格模式全量回归 134 绿 ③GL 模式帧时间 <8ms 记录入档

#### Qt5→PyQt6 迁移与回调防护（一次性根治，2026-09-13 定案）

> 诊断定案：GL 探针的 127 硬崩 = **Qt 回调（paintGL/initializeGL）内抛出未捕获 Python 异常时，PyQt6 立即 fail-fast 终止进程**（0xC0000409，零输出）——与 NVIDIA 驱动、透明窗、Acrylic 无关（二分实测：透明窗/QOpenGLWidget 显示/离屏着色器编译全部正常）
> 已锁定并修正的 API 错误：`context().functions()`（PyQt6 不存在 → `QOpenGLVersionFunctionsFactory.get(vp, ctx)`）；`setAttributeArray(0, tuple, 2)` 三参数重载不存在 → `setAttributeBuffer + VBO`
> 三层根治方案：①全仓排查 Qt5 遗留 API 逐个替换为 PyQt6 正确写法 ②所有 Qt 回调（paintGL/paintEvent/initializeGL/resizeEvent 等）一律 try/except 包裹，异常降级为纯色/跳过绘制 + logger.error，绝不外抛 ③每条降级都落日志，问题可查
> 验收：回调防护探针（故意触发异常 → 进程存活 + 降级生效）+ 栅格回归 134 绿 + GL 模式真机走查

### PL008 完成记录（2026-09-13）

- 探针三验证：GL 上下文/文字叠层/玻璃样例全部实现（.temp/probe_pl008_gl.py）；**发现本机 glDrawArrays 驱动层 GPF（进程 127 硬崩，零输出）**，二分定位：透明窗/QOpenGLWidget 显示/离屏着色器编译均正常，崩溃在首次绘制调用原生层——与 y.problems#6 同家族环境问题
- 处置（按用户定案"探针仅建议、不设止损"）：gl_enabled 默认 false 保持关闭，栅格路径不受影响（回归 134 绿）；GL 代码全量保留，待驱动/环境复查后重测（probe_pl008_gl.py 一键复测）
- 版本 bump 0.5.5.0 五处同步 + m.milestone 条目

### PL009：UI3.0 铺开——侧栏药丸 + 六页迁移（V0.5.6.0）

> 交付物：ui/panels/glass_nav.py（GlassNavRail）+ 六页 GlassCard 切 GL 模式 + main_window 装配分支
> 技术要点：

- GlassNavRail(QWidget)：竖排玻璃药丸（icon + 文字 Qt 叠层、SDF 玻璃面 GL 绘制），选中金描边 #E4B36A，hover/选中呼吸着色器化；点击发 navigate(page_id) 信号，main_window 现有 switchTo 逻辑接收——只换皮不换交互
- 六页迁移 = GlassCard 构造加 gl_mode 参数逐页切换（时钟→倒计时→世界时钟→天气→闹钟→设置），每页迁移后真机走查再进下一页
- 主题联动：设置页切深浅色 → glass_canvas.set_light_field(theme) 重上传纹理（配色仍取 ui.json field 双套）；降级模式自动回 qfw 导航
  > 出口标准：六页真机逐页走查确认 + 全量回归绿 + 关 GL 降级模式六页功能无损

### PL009 返工：玻璃渲染修复——预乘合成、量纲归一与立体感补齐（2026-09-13 定案，并入 V0.5.6.0）

> 背景：真机走查判定玻璃效果整体失效，诊断报告定案九项缺陷。根因一：PL008 探针
> 着色器（uv 归一化空间）移植主程序时改写为设备像素空间，效果参数量纲未随迁——
> rim 带宽/折射偏移缩小数百倍，玻璃面"画了但视觉不存在"（FBO 实测面内外色差仅
> 2/255、rim 增量 6/255）。根因二：shader 输出直通色而 Qt 合成假定预乘 alpha，
> Acrylic 被 100% 盖死，透壁纸全链失效。另：光晕 y 语义颠倒、主 shader 缺立体感
> 三要素、多页卡面叠画、面数截断（18 面 > 8 上限）。
> 返工要点（任务组 PL009.09-.14）：

- 预乘 alpha：gl_FragColor 输出 col×alpha（Qt 合成假定预乘；普通合成模式不变、
  画布保持子控件下层）——背景≈0.55 / 玻璃面≈0.88 双档半透明，壁纸模糊按比例透出，
  厚玻璃微透；文字在画布上层清晰度天然不受影响（否决 onTop 路线：玻璃面会雾化盖字）
- 量纲归一：着色器整体回 uv 归一化空间（u_rect/radius 注入前除以分辨率），rim/
  折射/色散参数按 PL008 探针验证量纲回迁
- 立体感三要素：顶部镜面高光带（探针 spec 迁回）+ 双带边缘（外亮线+内侧收暗）+
  SDF 偏移投影（厚玻璃体积感，对照 Liquid Glass 参考图）
- 光晕 y 语义：ui.json 为 Qt 坐标（0=顶），注入前 1-y 翻转对齐 GL
- 场景可见性：GlassSurface.visible + GlassCard show/hideEvent 同步，隐藏页不参与
  绘制；\_MAX_SURFACES 8→16
- 质量门：真机渲染断言探针（FBO 分区采样量化阈值）全过才进走查——PL009 首轮跳过
  渲染断言致量纲缺陷漏网，本环节升级为强制门
  > 返工出口：渲染断言探针全 PASS + 回归绿 + 冒烟 + 真机逐页走查（PL009.01-.08 随
  > 返工一并确认）；并入 V0.5.6.0 一次提交

### PL009 完成记录（2026-09-13）

- 交付：玻璃药丸导航（悬浮左缘/hover 呼吸/选中金描边）+ 六页 GL 迁移 + 画布铺底
  装配 + 主题联动 + 微黑透光背景定档（field alpha 0x23，壁纸透出 ~86%）
- 走查返工两轮定案三项根因（全部 FBO 取证）：①cov 面内外颠倒（`-d` 判向写反，
  玻璃混合自首轮整体失效）②Qt 合成假定预乘 alpha（直通色满亮覆盖，Acrylic 全灭）
  ③SDF 无纵横比校正（药丸圆角椭圆化）。修复：uv 量纲回迁 + 预乘输出 + aspect
  校正 + 亮度模型反转（白 veil gl_lift 26/34 + 高透 0.80）+ rim 细化方向性 +
  bezel 内亮带 + SDF 投影 + 隐藏页僵尸面消灭（注册延迟到首 show）
- 质量门：真机渲染断言探针 9/9（色差 26.3/rim 200/高光 28/预乘 0.14 档/光晕
  定位/可见性）+ 功能探针 15/15 + 回归 134 绿 + 降级对照 PASS + 用户走查确认
- 遗留：药丸 hover 呼吸等观感微调项后续走查持续收集（不阻塞收口）

### PL010：UI3.0 收口定版（V0.6.0.0）

> 收口三笔 + 文档：

1. 性能：paintGL 内 QElapsedTimer 计时（GL/栅格两模式各录 100 帧均值入档）；静态帧缓存断言（glass_scene 无 dirty 时跳过重绘）；tick/交互重绘 <8ms 实测
2. 崩溃：y.problems#6 带 GL 复测（GL 开关开/关 × 反复启停 20 次 × 多窗口），崩溃栈监控比对 logs/crash-\*.log
3. 回归：全量绿 + 降级模式六页功能断言
4. 文档：AGENTS 增"GL 渲染约定"节、t.hint 补 UI3.0 复盘、m.milestone 0.6.0.0 条目、版本五处同步
   > 出口标准：回归全绿 + 用户定版走查确认

## 附录 A005：全量代码审计报告（第 5 轮，Rust 侧首轮，2026-10-18）

> 范围：`rs/`（accel-core 18 源文件 + accel-app 33 源文件 + 集成测试与 example + 4 份静态配置 + 3 份 Cargo 清单 + 工具链/CI 脚本 + fixtures + 根文档 8 件）；**`.archived/`（Python 归档）按用户要求排除**，`.temp/`、`.history/`、`rs/target/`、`.mimosa/`、第三方依赖同样排除。
> 方式：核心域（interface/types/alarm/weather/settings/time_dilation/chinese_calendar/static_config/audio/data/util）主会话逐文件亲读；GUI 层（window/bus/nav/theme/logging/glass/widgets/pages/tools）、平台与基建配置、文档与夹具三路并行后由主会话逐条复核（高严重度项均代码级确证）。
> 状态：✅ 已修复（FIX005 全 33 条勾选，2026-10-18；四关卡 ALL_GREEN + 真窗探针 + render_probe 全绿）——**执行补录**：①`colors.*` 原为 `#RRGGBB` 而解析器只收 8 位 → 强调色/语义色全程走兜底（已修解析器 + 补 12 个语义色 token）；②原本表未列的 21 个死键（`glass.*.{fill_from,lift}`/`gl_enabled`/`scale.page_title`/`layout` 下 20 键之一部/`base.json` 五键）按"不长期保留废弃方案"删除；③`.14` 首版 `block_on(pop_error_scope)` 在 eframe 主线程**死锁**（真窗探针实证挂起）→ 改 `on_uncaptured_error` 处理器；④观察项 6 条提升为 P3 并已随 FIX005 修复（详见 x.progress.md FIX005 完成记录）

### 零、上轮修复复核清单

**无上轮（Rust 侧首轮）**。Python 时代 A001–A004 的修复对象已全量归档 `.archived/`，不构成回归复核对象；其豁免清单中「视觉设计不得向测试环境妥协」等条目已平移至 `AGENTS.md`。

### 一、P0–P3 修复清单（按严重度；P0 无）

> 性质：**遗留** = Python 时代同源缺陷随 parity 移植带入；**新增** = Rust 重构期间引入。★ = 本轮观察项经用户复核提升。

| #    | 级别 | 文件:行号                                                                                                                                                                                                                                                                                                                  | 类型            | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | 建议                                                                                                        | 性质      | 影响面                       |
| ---- | ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | --------- | ---------------------------- |
| 1    | P1   | accel-core/src/alarm.rs:529-546                                                                                                                                                                                                                                                                                            | 1 正确性        | 启动装载"过期一次性禁用"判据为 `created.date() < now.date()`：对"昨天 23:50 建、目标次日 08:00"（PL014.14 跨午夜快捷闹钟）在当日 08:00 前重启应用即被判过期并静默禁用 → 闹钟永不响（Python alarm_service.py:321-330 同逻辑，parity 平移缺陷）                                                                                                                                                                                                                                                                                                               | 判据改为"计划触发日 < 今天"（由 created_at + 时分推导 scheduled_date 后比较）                               | 遗留      | 闹钟服务                     |
| 2    | P1   | accel-app/src/window.rs:470-476 ＋ bus.rs:209-213,223                                                                                                                                                                                                                                                                      | 1 正确性        | 启动期不拉初始快照：`create_app` 以 `..UiState::default()` 起手且 core spawn 首帧不推事件，`drain` 仅在 ConfigSaved 时重拉 → 持久化闹钟、世界时钟城市卡、基准时区、倒计时目标启动全空至首次保存；`Bus::initial_prefs` 定义后零调用                                                                                                                                                                                                                                                                                                                          | create_app 内显式拉 get_alarms/get_world_pins/get_countdown_targets/last_timezone，或 core spawn 首帧推全量 | 新增      | 闹钟服务 / GUI 面板 / 跨模块 |
| 3    | P1   | accel-app/src/nav.rs:136                                                                                                                                                                                                                                                                                                   | 1 正确性        | `scene.set_selected(SURFACE_NAV, …)` 写在 `for page in PAGE_ORDER` 循环体内，被逐轮覆写为末位（Alarm）结果 → 仅 Alarm 页 GL 选中呼吸/金描边非零，其余四页 shader `u_sel` 恒 0                                                                                                                                                                                                                                                                                                                                                                               | `set_selected` 移出循环，循环后按 `state.current_page` 写一次                                               | 新增      | GUI 面板                     |
| 4    | P1   | accel-core/src/types.rs:139-140 ＋ interface.rs:494-497 ＋ accel-app/src/bus.rs:62,108                                                                                                                                                                                                                                     | 1/5 功能缺口    | 天气多城市未接线：`AddWeatherCity/RemoveWeatherCity` 零发送零处理（落入 `Some(other) => warn!`），`UiState.weather_cities` 无任何赋值路径 → 多城 chips/增删持久化不可达（PL014.13 声称已落地）                                                                                                                                                                                                                                                                                                                                                              | 补 UI 增删入口 + core 分发 + 变更后重拉；或降级单城并更正文档                                               | 新增      | 天气服务 / GUI 面板          |
| 5    | P2   | accel-app/src/window.rs:281（↔ config/static/ui.json:38-50）                                                                                                                                                                                                                                                               | 12 配置         | `pointer("/glass/gl_lift")` 路径不存在（实为 `glass.{dark,light}.gl_lift`）→ 恒走 `unwrap_or(0.10)`：token 从不生效、深浅不分；`glass.*.{gl_tint,fill_from,lift}` 亦零消费                                                                                                                                                                                                                                                                                                                                                                                  | 按生效主题读 `/glass/{mode}/gl_lift`，tint 注入 GlassSurface；或键提升顶层并补 token 断言                   | 新增      | 配置体系 / GUI 面板          |
| 6    | P2   | accel-app/src/logging.rs:11,25,30                                                                                                                                                                                                                                                                                          | 1/10 正确性     | `LOG_GUARD` 单体 `OnceLock<WorkerGuard>`：第二次 `set(console_guard)` 必失败且被 `let _ =` 吞掉 → console guard 立即 drop，init 后控制台日志实际丢失（文件日志正常）                                                                                                                                                                                                                                                                                                                                                                                        | 改 `OnceLock<(WorkerGuard, WorkerGuard)>` 或两个独立静态                                                    | 新增      | 日志                         |
| 7    | P2   | accel-app/src/window.rs:153-170 ＋ 484-497                                                                                                                                                                                                                                                                                 | 2 防御性        | 托盘与热键同时构造失败时二者皆 None，唯一可置 `quit_requested` 的通道全部缺失：关闭按钮走隐藏驻留后进程既无法显示也无法正常退出                                                                                                                                                                                                                                                                                                                                                                                                                             | tray/hotkeys 均缺失时关闭按钮直接走退出序列，或禁用隐藏驻留                                                 | 新增      | 主流程编排 / 托盘            |
| 8    | P2   | config/static/ui.json（约 39 键）＋ base.json（6 键）                                                                                                                                                                                                                                                                      | 3/12 配置       | 配置死键：ui.json 的 font_family/font_family_digits/gl_enabled/scale.page_title/scale.city_time/glass._.{fill_from,lift,gl_tint,gl_lift}/radius._/colors.{danger,tray_accent,tray_hand}/layout.*（20 键）零消费（值写死在代码）；base.json 的 quick_countdown_targets/rate_save_debounce_ms/progress_anim_ms/user_config 零消费                                                                                                                                                                                                                             | 逐一接线或删除；"该进配置却写死"须接线（不可豁免）                                                          | 遗留      | 配置体系                     |
| 9    | P2   | 多文件：pages/_.rs、pages/mod.rs:72-76、widgets/_.rs、window.rs:412,537、theme.rs                                                                                                                                                                                                                                          | 3 硬编码        | 视觉/业务字面量未 token 化：页偏移 (180,20)/(204,40)+add_space(156.0)（5 页重复）、颜色 from_rgb(228,117,106)（= colors.danger）、字号 12/14/15/16/18/24/34、圆角 16/12、环径 96（token 88）、滑轨 16（token 24）、快捷分钟 [15,30,60,240]、闹钟默认 sound_type/value、CHIP_SIZE 120×64、字体目录/文件名（install_fonts 忽略 font_family* token）                                                                                                                                                                                                           | 值收归 ui.json/base.json；页偏移抽公共 content_page_rect()                                                  | 遗留+新增 | GUI 面板 / 配置体系          |
| 10   | P2   | rs/fixtures/manifest.json:13-19                                                                                                                                                                                                                                                                                            | 夹具完整性      | manifest 的 sha256 清单缺 PL014 新增的 `festival_derive.json`（被 parity.rs 消费），README 声称覆盖"各夹具"（已登记 5 个哈希实测全部一致，无 P1）                                                                                                                                                                                                                                                                                                                                                                                                           | 补该夹具 sha256；generated_by 路径同步为 `.archived/export_fixtures.py`                                     | 新增      | 测试 / 文档                  |
| 11   | P2   | accel-app/src/pages/countdown.rs:152-179                                                                                                                                                                                                                                                                                   | 4/11 重复实现   | 页面自行 `parse::<NaiveDate>()`（仅 YYYY-MM-DD，强填 23:59:59），与声明为单一来源的 `tools::countdown::parse_target_text`（19/16/10 位）不一致 → 无法输入带时分目标，且绕过 Bus::send 直接用 cmd.try_send                                                                                                                                                                                                                                                                                                                                                   | 统一调用 parse_target_text，命令走 bus.send                                                                 | 新增      | GUI 面板 / 时间膨胀          |
| 12   | P2   | 多文件（app 侧 15 个文件）                                                                                                                                                                                                                                                                                                 | 11/6 契约       | app 直接消费 `static_config::Static`、`alarm::{PresetSound,AlarmDraft,Alarm}`、`audio::{play_preset,play_file}`、`settings::CountdownTarget`、`data::world_cities::{tz_of,all_names}`，与 AGENTS/z.plan「app 一切后端访问经 interface（唯一入口）」不符                                                                                                                                                                                                                                                                                                     | 收敛进 interface，或修订文档明确 token/DTO/纯常量可直取                                                     | 新增      | 跨模块 / 文档                |
| 13   | P2   | accel-app/src/bus.rs:124-126 ＋ pages/weather.rs:49-55                                                                                                                                                                                                                                                                     | 1 正确性        | `WeatherFailed` 只写 weather_errors，不清除同城旧成功数据 → 刷新失败时"红字失败 + 完整数据"并存，UI 自相矛盾                                                                                                                                                                                                                                                                                                                                                                                                                                                | 失败分支同时 weather.remove(&city)，页面渲染二选一                                                          | 遗留      | 天气服务 / GUI 面板          |
| 14   | P3   | accel-app/src/glass/painter.rs:63-69,148                                                                                                                                                                                                                                                                                   | 2/13 防御性     | `attach_pipeline` 文档承诺"失败返回 Err → 降级纯色背板"，函数体无任何 `return Err` 恒返 Ok → window.rs:259-268 降级分支不可达，真实错误走 wgpu uncaptured（默认 panic）                                                                                                                                                                                                                                                                                                                                                                                     | 用 device.push/pop_error_scope 捕获转 Err，或改述说明区                                                     | 新增      | GUI 面板                     |
| 15   | P3   | interface.rs:91,96,405、settings.rs:265、static_config.rs:78,96,112、data/world_cities.rs:45、data/timezones.rs:27,32、alarm.rs:52,66；app：widgets/glass_card.rs、pages/mod.rs:97-106、window.rs:21(SURFACE_SETTINGS)、glass/surface.rs(unregister/clear_dirty/dirty)、pages/mod.rs:131、tools/clock.rs:23,28、bus.rs:223 | 5 死代码        | 生产零调用死代码集合（app_static/ui_static/clear_cache/defaults_json/base_bool/ui_i64/ui_nested_str/coords_of/by_iana/iana_list/PresetSound::{display_name,from_index}/GlassCard 整件/SettingsPop 空实现/SURFACE_SETTINGS（只 set_visible 从不 register）/unregister/clear_dirty/dirty/next_page/progress_bounds/format_hms/initial_prefs）                                                                                                                                                                                                                 | 删除或接线；SURFACE_SETTINGS 要么注册要么删常量                                                             | 新增      | 跨模块                       |
| 16   | P3   | 多文件                                                                                                                                                                                                                                                                                                                     | 6/13 规范       | 说明区/注释失实：painter.rs:63-64（Err 承诺）、surface.rs:14（gl_tint 注入未发生）、window.rs:239-240（dirty 直连重绘：dirty 生产只写不读）、data/world_cities.rs:50（"48 城"实 50）、util/file_io.rs:88（"缩进 4"实 2）、settings.rs:282（"PL012 落地 Alarm 强类型"仍为 Vec<Value>）、data/mod.rs 说明区漏 world_cities.rs、logging.rs:126（guard 保活仅文件侧生效）                                                                                                                                                                                       | 逐条修正注释或补实现                                                                                        | 新增      | 文档 / 跨模块                |
| 17   | P3   | 多文件                                                                                                                                                                                                                                                                                                                     | 6 文档一致性    | ①README.md:115、AGENTS.md:25、w.study.md:14,56、rs/README.md:12 称"六页（…settings）"实为五页 + 设置浮窗（与 README.md:32 自相矛盾）；②README.md:58、rs/README.md:18 产物名 accelworld.exe 实为 accel-app.exe；③AGENTS.md:112 称 rs/config/user_config.json"已纳入版本控制"实不存在；④z.plan.md:4 头部仍写 PL015 进行中；⑤x.progress PL013.04 引"z.plan L 节"实为 K 节；⑥t.hint.md:48 引 AGENTS"TRACK_PAD"节已不存在；⑦源码悬空引用 pages/ime_sim.rs:1,46（PL015.08）、platform/hotkey.rs:129（PL015.06）；⑧pages/mod.rs 缺文件尾说明区（54 个 .rs 中唯一） | 逐条更正；"已完成"断言须与产物一致                                                                          | 新增      | 文档                         |
| 18   | P3   | accel-core/src/interface.rs:51,60；weather.rs:133-153,64-69                                                                                                                                                                                                                                                                | 4/2/11          | ①with_config_path 对同一路径 settings::load 调两遍；②series_numbers 以字符串 "HourlyNull" 运行期分派变体（stringly-typed）；③extract_hourly_daily 在 hourly 键缺失/非对象时直接返回空，即使 daily 合法也丢弃                                                                                                                                                                                                                                                                                                                                                | ①合并一次 load；②改枚举参数；③两者独立判定                                                                  | 新增      | 接口层 / 天气服务            |
| 19   | P3   | accel-core/src/interface.rs:395-406                                                                                                                                                                                                                                                                                        | 13 错误策略     | SetRate/ApplyRate 在倍率越界时 set_rate 返 false 后不推任何事件 → UI 乐观更新与后端状态静默偏离                                                                                                                                                                                                                                                                                                                                                                                                                                                             | 失败路径回推失败事件                                                                                        | 新增      | 时间膨胀 / GUI 面板          |
| 20   | P3   | accel-core/src/settings.rs:122-124                                                                                                                                                                                                                                                                                         | 2 防御性        | `from_json_value` 用 `serde_json::from_value::<UserConfigRaw>` + `expect("不可能失败")`，对非对象输入该断言不成立会 panic（当前 load 已前置对象判定故不可达，但函数为 pub）                                                                                                                                                                                                                                                                                                                                                                                 | 入口加对象判定返默认值，或改 Result                                                                         | 新增      | 配置体系（需验证触发面）     |
| 21   | P3   | accel-app/src/window.rs:97-104                                                                                                                                                                                                                                                                                             | 2 防御性        | `acrylic_applied` 在句柄失败/非 Win32/apply_acrylic 返 false 时一律置 true；首帧句柄未就绪即永久放弃 Acrylic                                                                                                                                                                                                                                                                                                                                                                                                                                                | 仅在真正调用 apply_acrylic 后置 true，或允许有限重试                                                        | 新增      | GUI 面板                     |
| 22   | P3   | accel-app/src/bus.rs:177-181,192-197；glass/surface.rs:82-92                                                                                                                                                                                                                                                               | 8/2/9           | ①send 用 try_send（容量 64），滑杆拖动期每帧 SetRate 可能满通道被静默丢弃；②drain 在 UI 帧线程同步执行 notify_alarm/play_alarm_sound；③MAX_SURFACES=16 未在 register 强制，仅打包时按 elevation 升序 take(16) 截断                                                                                                                                                                                                                                                                                                                                          | ①关键命令改 send().await 或去抖；②通知/音频移后台任务；③register 处拒绝/淘汰并记日志                        | 新增/遗留 | GUI 面板 / 性能              |
| 23   | P3   | 多文件（app）                                                                                                                                                                                                                                                                                                              | 9 性能          | 每帧分配热点：sync_page_visibility/register_page_surface 每帧 format!、weather_cities_view 每帧 Vec clone、world 页每帧 clone pins、countdown 页每帧 clone+sort、draw_list 每帧 Vec+sort、uniforms.to_bytes 每帧 1.2KB、accent_rgba 每次调用重做 pointer 解析                                                                                                                                                                                                                                                                                               | 缓存 id 串/几何、复用缓冲、accent 每帧算一次                                                                | 新增      | 性能                         |
| 24   | P3   | accel-app/src/bus.rs:231-237                                                                                                                                                                                                                                                                                               | 7 安全          | 自定义闹钟铃声 sound_value（用户配置）直接 play_file(Path::new(...))，无扩展名白名单/路径规范化                                                                                                                                                                                                                                                                                                                                                                                                                                                             | 校验扩展名（wav/mp3）+ 规范化，非法回退 preset                                                              | 遗留      | 闹钟服务 / 安全              |
| 25   | P3   | data/world_cities.rs:50；accel-core/Cargo.toml；accel-app/Cargo.toml:14,23；base.json:44                                                                                                                                                                                                                                   | 12 依赖卫生     | ①world_cities.rs 说明区"48 城"实 50；②egui_extras 声明零引用；③egui-wgpu 直写版本号违"一律走 workspace.dependencies"；④base.json 的 user_config token 未接线而 default_config_path 硬编码同值（双源）                                                                                                                                                                                                                                                                                                                                                       | 删未用依赖、迁 workspace 版本表、token 接线或删除                                                           | 新增/遗留 | 依赖与配置卫生               |
| 26   | P3   | tests/parity.rs（config_parity）；m.milestone.md:156→163                                                                                                                                                                                                                                                                   | 测试卫生 / 文档 | ①parity 用例在 temp_dir 建目录/文件后不清理，反复运行残留；②m.milestone 版本条目 0.5.3.2 直接跳 0.5.5.0，0.5.4.x 段无说明（需验证）                                                                                                                                                                                                                                                                                                                                                                                                                         | 临时目录清理或纳入沙箱；补一行说明                                                                          | 遗留      | 测试 / 文档                  |
| 27 ★ | P3   | accel-app/src/window.rs:66-82,125-170                                                                                                                                                                                                                                                                                      | 8 并发/时延     | 隐藏期托盘/热键事件仅靠 logic 帧驱动轮询（依 request_repaint_after ≤1s），事件最坏延迟约 1s；是否即时唤醒依赖 winit 消息泵                                                                                                                                                                                                                                                                                                                                                                                                                                  | 改事件驱动唤醒（hook/回调 request_repaint），至少补隐藏期响应时序探针                                       | 新增      | 托盘与音频                   |
| 28 ★ | P3   | accel-app/src/window.rs:153-170                                                                                                                                                                                                                                                                                            | 13 错误策略     | 退出序列 `SaveNow` 后立即 `Close`，`drop(runtime)` 可能取消尚未处理的命令（各变更路径已即时落盘，SaveNow 属冗余兜底）                                                                                                                                                                                                                                                                                                                                                                                                                                       | 关窗前等待后端确认（回执事件）或在说明区明确冗余语义                                                        | 新增      | 主流程编排                   |
| 29 ★ | P3   | accel-core/src/time_dilation.rs:119；chinese_calendar.rs:253                                                                                                                                                                                                                                                               | 2 防御性        | `rem_euclid(day_hours)`（rate<0.042 时 day_hours=0）与 `CAI_SHEN_DIRECTION[(month-1)]`（month∉1..=12）会 panic（当前无可达路径，属域外入参）                                                                                                                                                                                                                                                                                                                                                                                                                | 前置钳制/取模保护或 debug_assert 域校验                                                                     | 新增      | 时间膨胀 / 农历日历          |
| 30 ★ | P3   | accel-app/src/theme.rs:84-94；window.rs:244-248                                                                                                                                                                                                                                                                            | 1 正确性        | `auto` 主题下 GL token/纯色背板恒按深色，egui 侧用 ThemePreference::System → 系统浅色时二者不一致                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 补系统深浅探测（windows 注册表/egui 内建），使 GL 与 egui 同源                                              | 新增      | GUI 面板                     |
| 31 ★ | P3   | accel-core/src/util/file_io.rs:32                                                                                                                                                                                                                                                                                          | 6 文档          | 说明区称 starts_with 有"Windows 大小写语义容忍"，实为大小写敏感（两侧均 canonicalize 故通常一致）                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 更正注释措辞                                                                                                | 新增      | 文档                         |
| 32 ★ | P3   | accel-core/src/weather.rs:376-382                                                                                                                                                                                                                                                                                          | 3 配置/资源     | 请求参数 `forecast_days=7` 对 hourly 亦返回 7×24 点，UI 仅展示 24 点（多余数据白拉）                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | hourly 侧限定小时数（如 &forecast_hours=24）或文档说明                                                      | 新增      | 天气服务                     |

### 二、参考级观察项（记录不修；含回落理由）

> 本节仅列**经用户复核后仍维持观察级**的 7 条；另 6 条已提升为 P3（见上表 #27–#32），已同步定案豁免清单。

| 文件:行号                                                                                | 描述                                                                                 | 回落理由                                                  |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ | --------------------------------------------------------- |
| accel-app/src/nav.rs:13-46、widgets/ring.rs:16-34、widgets/slider.rs、widgets/chip.rs:9  | 派生的局部几何常量（rail_x/pill_w、ring inset 与段数、TRACK_PAD、窗口锚点 [16,-72]） | 绘制几何细节参数；除已并入 #9 的应 token 化项外无调参诉求 |
| accel-app/src/glass/shader.rs:96-131 等                                                  | shader 内算法常量（投影/衰减/rim/bezel/spec/色散）                                   | 有注释依据的算法参数（HINT002 逐条勾销），非缺陷          |
| accel-app/src/glass/shader.rs:221-225                                                    | to_bytes() 内每帧 assert_eq!(len, UNIFORMS_SIZE)                                     | 布局不变量、单测已锚定，改动布局时立即暴露属期望          |
| accel-core/src/alarm.rs:188                                                              | obj["sound_type"].as_str().unwrap()                                                  | 前置匹配已保证该键为字符串（可证明安全），仅风格问题      |
| rs/fixtures/manifest.json:12、z.plan.md 工程树与字段名                                   | manifest generated_by 与计划文本的路径/字段名漂移                                    | 属历史方案 spec 与已登记偏移（z.plan.md:899、910）        |
| accel-core/tests/parity.rs 静态计数 155                                                  | 与 m.milestone 快照计数 145（PL014 时点）不冲突                                      | 时点快照口径差异，非缺陷                                  |
| rs/Cargo.lock 多版本传递依赖（chrono-tz 0.8.6/0.10.4、thiserror 1/2、windows 0.61/0.62） | 直接依赖版本单一、清单一致                                                           | 第三方传递依赖，不构成漂移                                |

### 三、亮点

- 注释房规执行度高：54 个 `.rs` 中 53 个具备模块头 + 函数 `///` + 文件尾说明区（仅 `pages/mod.rs` 缺失，见 #17⑧），说明区普遍如实登记已知偏移与降级理由。
- 零硬编码主线成立：base.json 关键业务参数与 ui.json 的 field._/nav__/scale 三档/colors.primary 均接线消费；配置缺失/错型 panic 带键名。
- 可测性扎实：Clock trait（VirtualClock 拨钟）使闹钟调度全链无真睡眠；RetrySpec/IsRetryable 白名单分级；core 87 单测 + 18 项夹具 parity 集成覆盖五类 golden 快照。
- 安全与降级：URL 由构造期固定 base + 定义域校验坐标派生（SSRF 结构性消除）、禁跟随重定向、写白名单 + 原子写、转存/失败一律"日志 + 降级不崩"；平台能力失败均降级且非 Windows 编译期桩化同形。
- 架构不变量机器化：CI 第 4 关卡以 cargo tree 强制 core 依赖树零 egui/eframe；四关卡本地与 Actions 同集。

---

## 附录 A006：全量代码审计报告（第 6 轮，Rust 侧第 2 轮，2026-10-18）

> 范围：`rs/`（accel-core 18 源文件 + accel-app 33 源文件 + 集成测试与 example + 4 份静态配置 + 3 份 Cargo 清单 + 工具链与 CI（`rs/ci.ps1`、`.github/workflows/rs-ci.yml`）+ fixtures 8 份 + 根文档 9 件）；**`.archived/`（Python 归档）按用户要求排除**，`rs/target/`、`rs/logs/`、`.temp/`、`.mimosa/`、第三方依赖同样排除。
> 方式：核心域（interface/alarm/settings/static_config/time_dilation/chinese_calendar/weather/types/data/util）主会话逐文件亲读；GUI 层、平台与基建配置、文档与夹具三路并行后由主会话**逐条确证**（P1/P2 全部代码级复核；1 项天气疑点经 Open-Meteo 真机 API 外部校验**否证**）。
> 维度覆盖：13 类逐类对照；**第 7 类（安全）本轮无新增**——URL 构造期固定 base + 坐标定义域校验派生（SSRF 结构性消除）、禁跟随重定向、写白名单 + 原子写、铃声扩展名白名单（`accel-app/src/bus.rs:364-382`）均闭环在位。
> 状态：📌 待修复（FIX006 任务清单见 x.progress.md）

### 零、上轮（A005 / FIX005，提交 a17cdd2）修复复核清单

| 上轮条目                                                                                           | 现状                              | 证据（文件:行号）                                                                                                                                                                                                                                                                                                                                                                                           |
| -------------------------------------------------------------------------------------------------- | --------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| #1 #2 #3 #4 #5 #6 #7 #8 #10 #11 #12 #13 #18 #19 #20 #21 #22② #22③ #23 #24 #27 #29 #30 #31（24 项） | ✅ 仍在                           | `alarm.rs:220-245,536`（scheduled_at 判据）· `window.rs:474-479`（启动快照）· `nav.rs:136-138`（选中移出循环）· `bus.rs:117`（失败清旧数据）· `logging.rs:12-13`（双 guard）· `bus.rs:169-236`（CmdQueue + 副作用线程）· `surface.rs`（register 强制 MAX_SURFACES）· `theme.rs:118,129`（accent OnceLock）· `bus.rs:364-382`（铃声白名单）· `time_dilation.rs:58`+`chinese_calendar.rs:254-257`（越界兜底） |
| #9 视觉/业务字面量 token 化                                                                        | ⚠️ 修不彻底                       | 字号 11–34 仍散落 30+ 处、字面色/chip 尺寸/闹钟默认铃声未 token 化 → 本报告 #5                                                                                                                                                                                                                                                                                                                              |
| #14 attach_pipeline 错误降级                                                                       | ⚠️ 修不彻底                       | `glass/painter.rs:148-159` 恒返 Ok → `window.rs:291-293` Err 分支死代码；`painter.rs:240` 说明区仍称「编译失败返 Err 由调用方降级」→ #7                                                                                                                                                                                                                                                                     |
| #15 死代码清理                                                                                     | ⚠️ 部分（上轮判定保留，理由在案） | 清单内已删项确认清零；`surface.rs` 的 unregister/update_geometry/draw_list/total_count/dirty/clear_dirty、`SettingsPop`、`format_sound_button_name` 仍生产零调用 → #14                                                                                                                                                                                                                                      |
| #16 说明区/注释失实                                                                                | ⚠️ 修不彻底                       | `settings.rs:272`（悬空 `///`）、`settings.rs:283-287`（编号重复且自相矛盾）、`data/timezones.rs:51`（仍列已删 `by_iana/iana_list`）、`data/mod.rs:2,10`（「三表」实四表）、`interface.rs:983`（「48 城」实 50）→ #13                                                                                                                                                                                       |
| #17 文档一致性                                                                                     | ⚠️ 修不彻底                       | `pages/mod.rs` 仍缺文件尾说明区（**全仓 53 个 `.rs` 中唯一**）；`README.md:58` 产物名仍 `accelworld.exe`；`README.md:130` 仍列 `egui_extras`；`accel-app/Cargo.toml:7`、`pages/mod.rs:2`、RS 期文档仍写「六页」→ #12/#13                                                                                                                                                                                    |
| #22① 命令满载零丢失                                                                                | ⚠️ 修不彻底                       | CmdQueue 仅覆盖 `bus.send`；页面经 `bus.cmd_tx()`（`bus.rs:354-356`）拿原始 `Sender` 用 `try_send`（全仓 6 文件命中，含滑杆 SetRate 高频路径）→ #2                                                                                                                                                                                                                                                          |
| #25 依赖与配置卫生                                                                                 | ⚠️ 部分                           | 依赖表已收敛（版本归 workspace、`egui_extras` 已移除）；`README.md:130` 文档漏删、`ui.json` 死键 `scale.city_time`/`radius.xl` 未清 → #11/#13                                                                                                                                                                                                                                                               |
| #26 测试卫生（parity 临时目录）                                                                    | ⚠️ 部分                           | `parity.rs:538-555` 为「首尾 remove_dir_all」，非 RAII：中间断言 panic 则后置清理被跳过 → #20                                                                                                                                                                                                                                                                                                               |
| #28 退出等待保存回执                                                                               | ⚠️ 修不彻底                       | `bus.rs:64,124-126` 的 `save_ack` 只置位**从不复位** → 会话内任一次保存成功即令 `exit_ready`（`window.rs:411-414`）立即为真，等待被历史回执短路 → #6                                                                                                                                                                                                                                                        |
| #10 夹具完整性                                                                                     | ✅ 实测通过                       | `manifest.json` sha256 **6/6 一致**；`counts` **10/10 与实测一致**（`config_dirty_cases=22`、`n_probe=24` 等逐项吻合）                                                                                                                                                                                                                                                                                      |
| #32 hourly 取数限制                                                                                | ✅ 真机校验通过（非缺陷）         | 实测同 URL（`forecast_days=7&forecast_hours=24`）：`daily` 仍返回 **7 日**、`hourly` **24 点**；A 组「daily 退化」疑点经外部证据否证                                                                                                                                                                                                                                                                        |

> 结论：无行为性回归；24 项完整在位，8 项为**覆盖面缺口（修不彻底）**，均并入下方 P 级（不重复计数）。

### 一、P0–P3 修复清单（按严重度；P0 无）

> 性质：**遗留** = A005 已列未修/修不彻底；**新增** = 本轮新发现。★ = 本轮观察项经用户复核提升。

| #    | 级别 | 文件:行号                                                                                                                                                                                                                                                                                                                 | 类型             | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                         | 建议                                                                                                                      | 性质      | 影响面              |
| ---- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------- | --------- | ------------------- |
| 1    | P1   | accel-app/src/pages/world.rs:51-54,56,66-72 ＋ accel-core/src/interface.rs:263-274,288-296 ＋ config/static/base.json:14-23 ＋ fixtures/config_behavior.json:13-22                                                                                                                                                        | 1/12 正确性+配置 | 世界时钟 `world_pins` 域不一致：权威域为 IANA 时区串（默认值、golden 夹具、`set_base_timezone` 校验、`base_timezone` 高亮比对均 IANA），而页面按**城市名**检索 `world_cities::tz_of(city)` → 默认 8 城全部显示「--:--:--」、昼夜指示恒 true；点卡发 `SetBaseTimezone("")` 被后端拒绝；`AddWorldCity` 又追加城市名（`all_names()`，测试断言 `contains("东京")`）→ 混合域，任一消费端都不可能同时正确                                                          | 统一为 IANA：页面直接 `now_in_tz(utc, city)` 解析；添加下拉按「城市名→IANA」映射（`AddWorldCity` 收名转 tz）或直接列 IANA | 新增      | GUI 面板 / 跨模块   |
| 2    | P2   | accel-app/src/bus.rs:354-356 ＋ pages/mod.rs:82 ＋ pages/{clock,countdown,world,weather,alarm}.rs（`try_send` 共 6 文件）                                                                                                                                                                                                 | 1/9 正确性+性能  | #22① 待发队列被绕过：页面经 `bus.cmd_tx()` 取原始 `Sender` 用 `try_send`（滑杆拖动 SetRate 高频路径在内），通道满时静默丢弃；提交注记「滑杆拖动不再丢命令」实际只覆盖 `bus.send`（全仓仅 1 处）                                                                                                                                                                                                                                                              | `cmd_tx` 改返回走 CmdQueue 的出口（或页面统一 `bus.send`，提供 `send_cmd`）                                               | 遗留      | GUI 面板 / 性能     |
| 3    | P2   | accel-core/src/chinese_calendar.rs:149,154,181 ＋ accel-app/src/pages/countdown.rs:110-111 ＋ widgets/chip.rs:62-63                                                                                                                                                                                                       | 5 死接线         | PL014.07 承诺未兑现：`next_spring_festival`/`year_chips` 生产零调用（仅 core 夹具测试消费），倒计时页无「默认派生目标（春节）」与「节日 chips」接线 → 空态显示「暂无目标」；页面与 chip 注释却已宣称派生存在；`x.progress.md:364` 该条标 [x]                                                                                                                                                                                                                 | 倒计时页装配期派生默认目标（不落盘）+ `year_chips` 渲染；或作废该承诺并同步注释与 x.progress                              | 新增      | 农历日历 / GUI 面板 |
| 4    | P2   | accel-app/src/pages/weather.rs:16-56 ＋ accel-core/src/interface.rs:399-531 ＋ window.rs:474-479                                                                                                                                                                                                                          | 2/1 防御性       | 冷启动天气整段空白：core spawn 首帧只推 Tick，装配期 `fill_startup_snapshot` 拉闹钟/城市/倒计时/时区但不含天气，页面也无首帧拉取 → 天气页在用户点击「⟳ 刷新」/换城前一直空白（A005 #2 同源未覆盖天气域）                                                                                                                                                                                                                                                     | 装配期对 `last_city` 拉一次（或 core spawn 首帧推 WeatherUpdated）                                                        | 新增      | GUI 面板 / 跨模块   |
| 5    | P2   | pages/weather.rs:68,76,82,88,92,97,107,111,118,127、pages/world.rs:60、pages/alarm.rs:29,57-58,77,86、pages/clock.rs:35,67、pages/countdown.rs:92,105,120,123、widgets/{chip.rs:9,40,43,47,50; ring.rs:37,44,69; slider.rs:95,122,126}、nav.rs:202,207,216、theme.rs:160,166,180、accel-core/src/alarm.rs:101-102,362-368 | 3 硬编码         | #9「视觉/业务字面量收归 token」未落实：字号 11/12/14/15/16/18/24/34 散落 30+ 处（`weather.rs:68` 34.0 与 `scale.std_time=34` 双源；`world.rs:60` 18.0 对应死键 `scale.city_time`）；字面色 (60,60,60,60)/(70,70,80,90)/(60,60,72,120)、`white_alpha(6)`、`corner(8)`；`CHIP_SIZE 120×64`；闹钟默认 `sound_type/value` 双端硬编码（A005 #9 明列的「该进配置却没进」）                                                                                         | 按 ui.json `scale.*`/`colors.*` 补键并接线（含 chip 尺寸）；默认铃声入 base.json 并双端消费                               | 遗留      | GUI 面板 / 配置体系 |
| 6    | P3   | accel-app/src/bus.rs:64,124-126 ＋ window.rs:175-186,411-414                                                                                                                                                                                                                                                              | 1/13             | #28 修复不彻底：`save_ack` 只置位不复位 → 退出序列「等 SaveNow 回执」被会话内历史回执短路（效果等同原「SaveNow 后立即 Close」）；影响低（各变更路径已即时落盘，SaveNow 属冗余兜底）                                                                                                                                                                                                                                                                          | 进入退出序列先复位 `save_ack`，或按 SaveNow 序号匹配回执                                                                  | 遗留      | 主流程编排(main)    |
| 7    | P3   | glass/painter.rs:148-159,240 ＋ window.rs:291-293,838                                                                                                                                                                                                                                                                     | 5/6/13           | #14 修复不彻底：`attach_pipeline` 恒返 Ok → `window.rs:291-293` Err 降级分支不可达（死代码）；`painter.rs:240` 说明区仍称「编译失败返 Err 由调用方降级纯色」，与函数体注释「本函数恒 Ok」自相矛盾                                                                                                                                                                                                                                                            | 删死分支并统一说明区措辞（真实降级 = frame 无 `wgpu_render_state`）                                                       | 遗留      | GUI 面板 / 文档     |
| 8    | P3   | accel-app/src/pages/countdown.rs:165-168                                                                                                                                                                                                                                                                                  | 1/2              | 目标输入 DST 歧义静默改写：`Local.from_local_datetime(&at).single().unwrap_or_else(Local::now)` 在歧义/不存在时刻把用户所填目标改成「现在」（立即到点）；中国区无 DST 故当前不可达                                                                                                                                                                                                                                                                           | 歧义分支用 `earliest()/latest()` 或提示用户，不静默落 now                                                                 | 新增      | GUI 面板            |
| 9    | P3   | accel-core/src/interface.rs:427-437                                                                                                                                                                                                                                                                                       | 8/9              | `RefreshWeather` 每命令 `tokio::spawn` 且克隆 `evt_tx`：连续点刷新无上限并发请求（无 in-flight 去抖）；`Quit` 后任务仍持 `evt_tx` → `evt_rx` 闭合推迟至任务结束                                                                                                                                                                                                                                                                                              | 单航班去抖（in-flight 标志）或 JoinSet 统一取消；Quit 时 abort 在飞任务                                                   | 新增      | 天气服务 / 接口层   |
| 10   | P3   | accel-app/src/theme.rs:118-138,249-270 ＋ window.rs:89,311,317 ＋ pages/mod.rs:93-100                                                                                                                                                                                                                                     | 9                | #23 只缓存了 accent：`glass_lift`/`glass_tint`（背板每帧 2 次）、`ink`（每页每帧多次）、`layout_i64`/`radius_px`/`font_size`、`quick_alarm_minutes`（每帧数组解析 + Vec 分配）仍逐帧 pointer 解析                                                                                                                                                                                                                                                            | 缓存到 `OnceLock` 或每帧取一次向下传（`quick_alarm_minutes` 缺键 panic 属「嵌入配置快速失败」，仅性能项）                 | 遗留      | 性能                |
| 11   | P3   | config/static/ui.json:6,47 ＋ accel-app/src/theme.rs:196                                                                                                                                                                                                                                                                  | 12/6             | 配置死键清尾：`scale.city_time(20)`、`radius.xl(24)` 全仓零消费（A005 #8 已列，未清）；`theme.rs:196` 注释仍列已删键 `page_title`                                                                                                                                                                                                                                                                                                                            | 接线或删除两键；注释同步                                                                                                  | 遗留      | 配置体系 / 文档     |
| 12   | P3   | accel-app/src/pages/mod.rs（文件尾）＋ :2                                                                                                                                                                                                                                                                                 | 6                | #17⑧ 漏改：仍缺 `// ===== 说明区 =====`（全仓 53 个 `.rs` 中唯一）；且 `:2`「六页实体」与 `:32`「五页 struct」、`:115`「五页实体」自相矛盾                                                                                                                                                                                                                                                                                                                   | 补文件尾说明区；统一为「五页 + 设置浮窗」                                                                                 | 遗留      | 文档                |
| 13   | P3   | README.md:58,130＋accel-app/Cargo.toml:7＋x.progress.md:356／z.plan.md:839,1114／m.milestone.md:219＋x.progress.md:5／z.plan.md:4＋accel-core/src/interface.rs:983＋data/timezones.rs:51＋data/mod.rs:2,10＋settings.rs:272,283-287＋platform/tray.rs:133                                                                 | 6                | 文档/说明区批量残留：①产物名 `accelworld.exe`（实为 `accel-app.exe`，与 rs/README.md:18 冲突）；②依赖表仍列已移除的 `egui_extras`；③Cargo description 与 RS 期文档仍写「六页」；④x.progress:5／z.plan:4 状态表述仍含 FIX005 进行中语义；⑤测试注释「48 城」实 50；⑥说明区仍列已删 API；⑦「三表」实四表；⑧settings.rs:272 悬空 `///`（描述已删函数）、:283-287 编号重复且自相矛盾；⑨tray.rs:133 与 132 自相矛盾（token 已删 vs 留 base.json）——⑨为**修复引入** | 逐条更正（建议并入一次文档清扫）；「已完成」断言须与产物一致                                                              | 遗留+新增 | 文档                |
| 14   | P3   | glass/surface.rs:105,117,178,185,192-202 ＋ pages/mod.rs:102-113 ＋ tools/alarm_text.rs:23                                                                                                                                                                                                                                | 5                | 生产零调用余留（上轮判定保留，理由已登记）：`unregister`/`update_geometry`/`draw_list`/`total_count`/`dirty`/`clear_dirty`、`SettingsPop`（空 impl + `open` 零读写）、`format_sound_button_name`；`surface.rs:206,208` 说明区仍称「输出 draw_list（painter 消费）」而 painter 已改 `surfaces()` 栈数组                                                                                                                                                       | UI 雕刻阶段清理或接线；说明区同步                                                                                         | 遗留      | 跨模块 / 文档       |
| 15   | P3   | accel-app/src/pages/mod.rs:73 ＋ 五页各自 `register_page_surface`（clock.rs:35 等）                                                                                                                                                                                                                                       | 4                | 同一帧对当前页玻璃面注册两次（容器一次 + 页内一次），幂等但冗余（每帧多一次几何写入与脏标记）                                                                                                                                                                                                                                                                                                                                                                | 去掉页内重复注册，统一由容器负责                                                                                          | 新增      | GUI 面板            |
| 16   | P3   | accel-app/src/bin/render_probe.rs:252-253                                                                                                                                                                                                                                                                                 | 6                | 断言 3 注释称「卡片顶缘像素 y=290」，实际 `rect(170,190,300,100)` → y∈[190,290]，y=290 为底缘；采样距离描述（1.3px / 2px）需校准                                                                                                                                                                                                                                                                                                                             | 更正为「底缘」并校准措辞                                                                                                  | 新增      | 测试 / 文档         |
| 17   | P3   | accel-app/src/bin/render_probe.rs:199-205                                                                                                                                                                                                                                                                                 | 2                | `let _ = device.poll(PollType::Wait{…})` 丢弃结果；poll 出错则随后 `rx.recv()` 无超时 → 探针可能永久挂起                                                                                                                                                                                                                                                                                                                                                     | 判 poll 结果或改 `recv_timeout` 兜底                                                                                      | 新增      | 测试                |
| 18   | P3   | rs/ci.ps1:19-24 ＋ .github/workflows/rs-ci.yml:47-54                                                                                                                                                                                                                                                                      | 2/4              | 关卡 4 未校验退出码（1–3 关卡均检）：`cargo tree` 失败 → `$tree` 为空 → `-match` 假 → 静默通过                                                                                                                                                                                                                                                                                                                                                               | 关卡 4 后加 `if ($LASTEXITCODE -ne 0) { … exit 1 }`（两处同改）                                                           | 新增      | 测试                |
| 19   | P3   | rs/Cargo.toml:30                                                                                                                                                                                                                                                                                                          | 12               | `windows` 依赖声明 feature `Win32_UI_WindowsAndMessaging` 全仓零使用（仅用 Foundation/Graphics_Dwm/UI_Controls）                                                                                                                                                                                                                                                                                                                                             | 删除该 feature                                                                                                            | 新增      | 配置体系            |
| 20   | P3   | accel-core/tests/parity.rs:538-555                                                                                                                                                                                                                                                                                        | 2/10             | 临时目录清理非 RAII（见零节 #26）：中间 panic 则跳过后置清理，`%TEMP%/accel_cfgparity_*` 残留                                                                                                                                                                                                                                                                                                                                                                | 改 drop guard / TempDir                                                                                                   | 遗留      | 测试                |
| 21   | P3   | accel-core/src/weather.rs:356-361                                                                                                                                                                                                                                                                                         | 12               | `custom()` 构造内 `ttl: Duration::from_secs(1800)` 写死，与 base.json `weather_cache_ttl` 双源（token 改动后该构造不再同步）                                                                                                                                                                                                                                                                                                                                 | 默认 TTL 提为常量或由调用方注入                                                                                           | 新增      | 天气服务 / 配置体系 |
| 22   | P3   | accel-core/src/interface.rs:180-182 ↔ :269-271                                                                                                                                                                                                                                                                            | 11               | 同域「已存在」幂等语义相反：`set_weather_city` 同名返 true、`add_world_city` 同城返 false                                                                                                                                                                                                                                                                                                                                                                    | 统一并登记说明区                                                                                                          | 新增      | 接口层              |
| 23   | P3   | accel-core/src/data/world_cities.rs:1 ＋ interface.rs:150-154 ＋ data/cities.rs:36-38                                                                                                                                                                                                                                     | 12/6             | 城市数据源双声明：`world_cities.rs:1` 自称「世界时钟/天气多城市共用统一城市表」，而天气候选实取 `cities` 表（17 城，rs/data/cities.json）；两表并存（world_cities 50 城）                                                                                                                                                                                                                                                                                    | 统一数据源或更正注释与表职责                                                                                              | 遗留      | 跨模块 / 文档       |
| 24   | P3   | accel-app/src/pages/weather.rs:137 ＋ bus.rs:307-350                                                                                                                                                                                                                                                                      | 5/10             | 冗余语句 `let _ = cmd;`（cmd 上文已多次使用）；`drain` 返回消费条数被调用方丢弃，说明区称「帧计数/节奏探针用」失实                                                                                                                                                                                                                                                                                                                                           | 删除或使用                                                                                                                | 新增      | GUI 面板 / 文档     |
| 25   | P3   | widgets/ring.rs:81 ＋ widgets/mod.rs:10 ＋ widgets/chip.rs:62-63 ＋ pages/mod.rs:2 ＋ glass/surface.rs:206,214                                                                                                                                                                                                            | 6                | 说明区/注释失实批量：ring 称 `progress_ring_size`「PL015 观感轮接 token」实已接线（clock.rs:56）；chip 声称消费方含 countdown/world/weather 实仅 clock；surface 见 #14                                                                                                                                                                                                                                                                                       | 逐条更正                                                                                                                  | 遗留      | 文档                |
| 26 ★ | P3   | accel-core/tests/parity.rs（config_parity 断言面）＋ fixtures/manifest.json                                                                                                                                                                                                                                               | 10 可测性        | 夹具计数未被断言：manifest 的 `config_dirty_cases=22`/`n_probe=24` 等计数仅由主会话手工实测复核，测试仅遍历数组 → 计数漂移不被捕获                                                                                                                                                                                                                                                                                                                           | parity 补 `assert_eq!` 断言 manifest counts 全字段（或至少上述两项）                                                      | 新增      | 测试                |
| 27 ★ | P3   | accel-app/src/pages/clock.rs:47 ＋ accel-core/src/time_dilation.rs                                                                                                                                                                                                                                                        | 2 防御性         | `remaining_hours / day_hours` 理论除零：`day_hours` 由 rate 派生，`rate_min` 配置改至 <0.042 时可达（当前 rate_min=1.0 不可达）                                                                                                                                                                                                                                                                                                                              | 前置 `day_hours.max(1)` 钳制或 `debug_assert` 域校验                                                                      | 新增      | 时间膨胀 / GUI 面板 |
| 28 ★ | P3   | accel-app/src/platform/acrylic.rs:4 ＋ platform/{hotkey,tray}.rs 非 Windows 桩                                                                                                                                                                                                                                            | 12/6             | 非 Windows 构建面缺口：`#[cfg(windows)]` 块内的 `use tracing::error` 在非 Windows 构建产生 unused_imports 告警；非 Windows 桩缺 `hotkey::shortcut_specs/parse_binding`、`tray::ID_*/command_for` 对等导出（均为 pub，当前无外部调用）                                                                                                                                                                                                                        | 导入移入 cfg 块（或整体 `#[cfg]`）；桩补齐对等导出面                                                                      | 新增      | 托盘与音频          |
| 29 ★ | P3   | accel-core/examples/lunar_compare.rs:82-91                                                                                                                                                                                                                                                                                | 4 重复实现       | `cmp` 闭包两个 `{:>2}` 恒传字面量 `0,0`（月/日占位残迹），输出冗余列                                                                                                                                                                                                                                                                                                                                                                                         | 删除冗余占位或传真实月/日                                                                                                 | 新增      | 测试                |

### 二、参考级观察项（记录不修；含回落理由）

> 本节仅列**经用户复核后仍维持观察级**的 18 条；另 **4 条已提升为 P3**（见上表 #26–#29 ★），已同步定案豁免清单。

| 文件:行号                                                                | 描述                                                                                           | 回落理由                                                              |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| accel-app/src/nav.rs:38-45,88,110,143,234、widgets/{ring,slider,chip}.rs | 派生局部几何常量（rail_x/pill_w/pill_h、TRACK_PAD、环 inset 与段数、chip 内距）                | 绘制几何细节参数，无调参诉求（A005 豁免延续；应 token 化项已并入 #5） |
| accel-app/src/glass/shader.rs:61-72,95-131、surface.rs:31-34             | shader 材质算法常量与 GlassSurface 默认值                                                      | 有注释依据的材质参数（HINT002 逐条勾销，A005 复核零变化）             |
| accel-app/src/glass/shader.rs:221-225                                    | `to_bytes()` 内每帧 `assert_eq!(len, UNIFORMS_SIZE)`                                           | 布局不变量、单测已锚定，改动布局即暴露属期望                          |
| accel-core/src/alarm.rs:63-71,170                                        | `PRESET_SOUND_CONFIG` 枚举参数表；`obj["sound_type"].as_str().unwrap()`                        | 有注释依据的固定枚举表；前置 match 已保证该键为字符串（可证明安全）   |
| accel-core/src/interface.rs:24,549-551                                   | `BUS_CAPACITY=64`；每调用 `settings::load`（无缓存，磁盘 IO）                                  | 单次使用常量；说明区已登记为已知偏移，调用频率低（非逐帧）            |
| accel-core/src/weather.rs:307-308                                        | `LAT_RANGE/LON_RANGE` 地理定义域常量                                                           | 地理常量、有注释依据（SSRF 校验用）                                   |
| accel-core/src/data/world_cities.rs:18                                   | world_cities.json 置 config/static/ 而其余表在 rs/data/（include_str 跨约定）                  | 说明区已登记 z.plan 执行偏移，非缺陷                                  |
| accel-core/tests/parity.rs:571                                           | 「数据三表 parity」未含 world_cities 表断言（该表由内联单测覆盖规模/唯一性/tz）                | 覆盖方式差异，非缺失                                                  |
| accel-core/src/settings.rs:216、alarm.rs:212                             | `to_json_value` 用 `.expect("不可能失败")`                                                     | 全字段 serde 可序列化，不可达                                         |
| accel-app/src/platform/notify.rs:5、tray.rs 菜单文案、acrylic.rs:7       | AUMID / 中文菜单文案 / `DWMSBT_TRANSIENTWINDOW`                                                | 平台常量与 UI 文案，单次使用无调参场景                                |
| accel-app/src/bin/render_probe.rs:13-15                                  | 断言阈值（12 / 60 / BG_ALPHA_RANGE）                                                           | 有注释依据的探针基线（PL013.07 实测），非业务参数                     |
| rs/fixtures/README.md:13-14                                              | 「双跑 sha256 可再生性检验」依赖已归档的 `.archived/export_fixtures.py`（gitignore 不入库）    | 库内不可复现，登记不修                                                |
| accel-app/src/pages/ime_sim.rs（整文件 `#![cfg(test)]`）                 | 仅测试模块                                                                                     | 设计定案（真机 IME 实测取消）                                         |
| accel-app/src/window.rs:692-696                                          | 字体搜索目录固定 `C:/Windows/Fonts` 等                                                         | 平台集成路径常量（族名已 token 化）                                   |
| accel-app/src/theme.rs:211,238,277                                       | accent/tint 键损坏兜底色值                                                                     | 纯防御路径，键齐备时不可达                                            |
| accel-core/src/alarm.rs:560-570                                          | `quick_target(minutes, now)` 注入 `now` 而落库 `created_at` 取真实钟（测试注入与落库或不同源） | 生产路径两者同源，仅测试语义缝隙                                      |
| y.problems.md:18-19                                                      | 状态列「见 #6/#7」行内自引用                                                                   | 轻微表述瑕疵                                                          |
| z.plan.md:830,910                                                        | 「总纲修订二」仍列 `egui_extras`                                                               | 历史定案 spec（A005 已豁免历史 spec 漂移）                            |

### 三、亮点

- 注释房规执行度高：53 个 `.rs` 中 52 个具备模块头 + 函数 `///` + 文件尾说明区（唯一缺失即 #12），说明区普遍如实登记已知偏移与降级理由。
- 零硬编码主线成立：base.json 业务参数与 ui.json 的 `field.*`/`nav.*`/`scale`/`colors.primary` 均接线消费；配置缺失/错型 panic 带键名（快速失败可定位）。
- 可测性扎实：`Clock` trait（VirtualClock 拨钟）使闹钟调度全链无真睡眠；`RetrySpec`/`IsRetryable` 白名单分级；全量测试 163（app 54 + core 91 + parity 18）含新加的命令零丢失与副作用线程两条回归。
- 安全面闭环：URL 由构造期固定 base + 坐标定义域校验派生（SSRF 结构性消除）、禁跟随重定向、写白名单 + 原子写、铃声扩展名白名单；平台能力失败一律降级不崩，非 Windows 编译期桩化同形。
- 架构不变量机器化：CI 第 4 关卡以 cargo tree 强制 core 依赖树零 egui/eframe；四关卡本地与 Actions 同集。
- 夹具完整性实测达标：manifest 哈希 6/6、计数 10/10 与实测一致（A005 #10 已彻底闭环）。
- 上轮修复到位率高：32 项中 24 项完整在位，8 项缺口均为「覆盖面」而非「回退」；本轮 P1 的唯一根因（world_pins 域）为 A005 未触及的真实盲区。

---

## 附录 A007：全量代码审计报告（第 7 轮，Rust 侧第 3 轮，2026-10-18）

> 范围：`rs/`（accel-core 18 源文件 + accel-app 33 源文件 + 集成测试与 example + 4 份静态配置 + 3 份 Cargo 清单 + 工具链与 CI（`rs/ci.ps1`、`.github/workflows/rs-ci.yml`）+ fixtures 8 份 + 根文档 9 件）；**`.archived/`（Python 归档）按用户要求排除**，`rs/target/`、`rs/logs/`、`.temp/`、`.mimosa/`、第三方依赖同样排除。
> 方式：核心域主会话亲读 + GUI 层／平台与基建／文档与夹具三路并行后由主会话**逐条确证**；`gen_id` 缺陷以 **rustc 同语言实证探头**（`.temp/genid_probe.rs`）复现；token 完备性以**机器化对账**（`.temp/a007_token_crosscheck.ps1`：零缺键、零死键）；上轮 30 项以 `.temp/a007_regression.ps1` 机器化复核（35 OK / 1 MISS，MISS 为注释历史引用非回归）。
> 维度覆盖：13 类逐类对照；**第 7 类（安全）本轮无新增**——URL 构造期固定 base + 坐标定义域校验（SSRF 结构性消除）、禁跟随重定向、写白名单 + 原子写、铃声扩展名白名单仍闭环；符号链接 TOCTOU 为已登记豁免（条件豁免）。
> 状态：✅ 修复完成（2026-10-22，FIX007 全 17 条落地——四关卡 ALL_GREEN + 测试 186 通过 + render_probe 0 FAIL + 真窗探针 exit 0；反向验收 `.temp/verify_fix007_accept.md`；执行补录三处口径修正见 x.progress FIX007 完成注记：gen_id 低 32 位建议算术不可行改计数+椒盐／weather_code 字符串按 Python 实测保留未知码回退／夹具迁移以 from_json_value 透传域为回归锁）

### 零、上轮（A006 / FIX006，提交 c24d957）修复复核清单

机器化复核 35 项 OK；逐项判定（**16 项完整在位 / 14 项存在缺口**，无行为性回退）：

| 上轮条目                                                                                                                                                                                                                                                                     | 现状                | 证据                                                                                                                                                                                           |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| #2 命令出口 · #4 冷启动天气 · #5 token 化 · #6 save_ack 复位 · #8 DST 歧义 · #11 配置死键 · #12 pages/mod.rs 说明区 · #17 探针兜底 · #18 CI 关卡 4 退出码 · #19 未用 feature · #20 parity RAII · #24 冗余语句 · #25 注释失实 · #27 day_hours 钳制 · #29 lunar_compare · 收尾 | ✅ 仍在（16 项）    | `rg` 各项符合；本轮实测夹具 **sha256 6/6 + counts 10/10** 与实测一致；配置 token 对账**零缺键零死键**                                                                                          |
| #1 世界时钟域统一                                                                                                                                                                                                                                                            | ⚠️ 引入新缺陷       | 按 `city.tz` 落盘到位（`interface.rs:276-280`），但**同 tz 多城身份丢失** → #2                                                                                                                 |
| #3 节日派生接线                                                                                                                                                                                                                                                              | ⚠️ 部分             | 已接线（`countdown.rs:119,170`），引入每帧农历重算（#7）与跨页 chip 面残留（#3）                                                                                                               |
| #7 管线死分支                                                                                                                                                                                                                                                                | ⚠️ 部分             | 代码已删（`window.rs:284-294`）；`window.rs:838` 说明区仍称「管线失败降级纯色背板」→ #11                                                                                                       |
| #9 天气去抖                                                                                                                                                                                                                                                                  | ⚠️ 部分             | 在飞表/去抖/Quit abort 到位；**任务自摘以城市键**（force 替换竞态）→ #5                                                                                                                        |
| #10 键缓存                                                                                                                                                                                                                                                                   | ⚠️ 部分             | theme 侧闭环；`window.rs:439-464 page_margins()` 未纳入 → #6                                                                                                                                   |
| #13 文档清扫 / #23 数据源职责                                                                                                                                                                                                                                                | ⚠️ 部分             | 代码注释已改；`README.md:107,159`、`w.study.md:35`、`interface.rs:261,263,295,1079`、`data/world_cities.rs:54`、`data/cities.rs:65,67`、`lib.rs:27`、`accel-app/Cargo.toml:45,48` 未同步 → #11 |
| #14 死代码裁决                                                                                                                                                                                                                                                               | ⚠️ 部分             | `static_config.rs:82,114`、`world_cities.rs:16`、`weather_codes.rs:58` 未裁决；`world_cities.rs:50-51` 悬空 `///` → #10                                                                        |
| #15 页卡重复注册                                                                                                                                                                                                                                                             | ⚠️ 漏改             | 页卡面正确；**chip 子面注册后从不隐藏** → #3                                                                                                                                                   |
| #16 探针注释                                                                                                                                                                                                                                                                 | ⚠️ 部分             | 断言段已改；同文件说明区 `render_probe.rs:320` 仍写「~1.3px」→ #11                                                                                                                             |
| #21 TTL 单源                                                                                                                                                                                                                                                                 | ⚠️ 未闭环           | `DEFAULT_CACHE_TTL` 与 `base.json weather_cache_ttl` 仍双处同值 → #9                                                                                                                           |
| #22 幂等语义                                                                                                                                                                                                                                                                 | ⚠️ 部分             | 幂等 true 已落地；重复 tz **静默不落盘无日志**、`remove_world_city` 入参域不对称 → #2                                                                                                          |
| #26 夹具计数断言                                                                                                                                                                                                                                                             | ⚠️ 部分             | 10 键中 7 键仅断言 `>0` → #12                                                                                                                                                                  |
| #28 非 Windows 编译期桩                                                                                                                                                                                                                                                      | ⚠️ 处置与表述不准确 | 文件级桩为**死代码**（`platform/mod.rs:7-12` 仅 `#[cfg(windows)]` 载入文件模块，`:14-76` 已有内联桩）；真缺口是 `acrylic.rs:5` 常量未 cfg → #4                                                 |

### 一、P0–P3 修复清单（按严重度；P0 无）

> 性质：**遗留** = A006 已列未修/修不彻底；**新增** = 本轮新发现。★ = 本轮观察项经用户复核提升。

| #    | 级别 | 文件:行号                                                                                                                                                                                                                                  | 类型      | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | 建议                                                                                                                                                 | 性质                    | 影响面                 |
| ---- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------- | ---------------------- |
| 1    | P1   | accel-core/src/alarm.rs:379-387（影响面 :438-503）                                                                                                                                                                                         | 1 正确性  | **`gen_id` 生成的 8 位 id 会碰撞**：`mix = (pid as u128) ^ nanos.rotate_left(64)`，`nanos < 2^64` 故 `rotate_left(64)` 等价 `<<64`，pid 只落低 32 位；`format!("{mix:08x}")[..8]` 取最高 8 个十六进制位 = nanos 的 bit32..63。**rustc 同语言实证**（`.temp/genid_probe.rs`）：同刻 pid=1234 与 987654 同为 `186cc6ac`；同刻间隔 1ms 连发 5 次 → 5 个 id 全同；粒度 = `2^32 ns ≈ 4.295 s`。后果：约 4.3s 内新建的多条闹钟共 id → `remove_alarm`/`toggle_alarm`/`get_alarm`（:444-482）只命中首条（删/开关错对象）；`check_alarms` 去重键 `last_triggered[id]`（:493-499）令「同时间不同标签」的两条闹钟只响一条；`AddAlarm` 的 (time,label) 去重不拦此情形。Python 对照 `uuid4()[:8]` 随机无碰撞。说明区 :590「pid×纳秒混合」亦失实 | 取 `mix` 低 32 位（`& 0xFFFF_FFFF`）或改为「pid 混入 + 时间戳 + 自增计数」/uuid；同步说明区                                                          | 新增                    | 闹钟服务               |
| 2    | P1   | config/static/world_cities.json ＋ accel-core/src/data/world_cities.rs:46-48 ＋ interface.rs:270-293 ＋ accel-app/src/pages/world.rs:51-53,72,82-89                                                                                        | 1/11      | **`world_pins` 在 tz 层丢失城市身份**：50 城表 IANA **有重复**（`Asia/Shanghai`×10、`Asia/Tokyo`×2、`Asia/Kolkata`×2、`America/Los_Angeles`×2）。`name_of_tz` 返首匹配名、`add_world_city` 按 `city.tz` 去重 → ①加入「大阪」落盘 `Asia/Tokyo`、卡片显示名反查为**「东京」**（错值，确定性）；②加入「上海/广州/…」时 tz 已常驻（默认含 `Asia/Shanghai`）→ **返回 true 但静默不落盘**（点击无反馈无日志）；③`remove_world_city(name: &str)` 实比较 IANA 串，与添加侧入参域不对称，误传城市名静默返 false                                                                                                                                                                                                                             | 统一常驻集**城市身份**（存城市名或 `name+tz` 复合键），`name_of_tz` 退化/删除；`remove_world_city` 参数改名并统一域；静默分支补日志                  | 新增（FIX006.1 副作用） | 世界时钟页 / 接口层    |
| 3    | P1   | accel-app/src/pages/clock.rs:105-109 ＋ pages/countdown.rs:178-189 ＋ window.rs:318-325 ＋ glass/surface.rs:84-102 ＋ glass/painter.rs:172-186                                                                                             | 1/9       | **chip 子玻璃面切页后永不隐藏**：clock 页 `lunar_main/phase/god` 与 countdown 页 `festival_{date}`（6 枚）经 `chip::show` 注册（默认 `visible=true`），而 `sync_page_visibility` 只对 `PAGE_ORDER` 五页卡面 `set_visible`、`set_tint_all` 只改 tint → 切页后 chip 矩形仍被 painter 每帧合成（CentralPanel 透明不遮盖）→ 游离玻璃矩形，违反 `window.rs:318` 自述。复合后果：chip id 以日期为键且从不 `unregister`，长期运行将逼近 `MAX_SURFACES=16`（页卡 5 + rail 1 + chip 9 = 15），此后新页卡面被 register 拒收 → 页卡玻璃整体消失                                                                                                                                                                                               | 切页时对非当前页 chip 子面统一 `set_visible(false)`（或 chip 注册携带页归属）；补断言「切页后非当前页可见面数=0」；`festival_*` 改固定 id 集或加注销 | 新增（FIX006.15 漏改）  | GUI 面板               |
| 4    | P2   | platform/tray.rs:129-144、hotkey.rs:98-111、notify.rs:42-46 ＋ platform/mod.rs:7-12,14-76 ＋ platform/acrylic.rs:5 ＋ x.progress.md:472、m.milestone.md:251                                                                                | 5/6/12    | **非 Windows 面处置与表述不准确**：`mod.rs:7-12` 仅 `#[cfg(windows)]` 载入三文件模块，非 Windows 走 `mod.rs:14-76` 内联桩 → 上轮在三个 `.rs` 内新增的 `#[cfg(not(windows))]` 块**永不被编译（死代码 + 与内联桩重复定义）**；`x.progress.md:472`「原无任何 cfg 桩→无法编译」与 `m.milestone.md:251` 同义句**可证失实**（`git show a17cdd2:…/platform/mod.rs` 已含内联桩）。真缺口：`acrylic.rs:5` 常量未 cfg 化 → 非 Windows `dead_code` 告警，房规「非 Windows 零告警」仍不成立（**需验证**：本机交叉检查被 `aws-lc-sys` 缺 Linux C 工具链阻断）                                                                                                                                                                                   | 删三处文件级死桩（保留内联桩）；该常量加 `#[cfg(windows)]`；订正两处文档措辞                                                                         | 新增                    | 跨模块 / 文档 / 构建   |
| 5    | P3   | accel-core/src/interface.rs:471-475（配合 :434-478、:554-561）                                                                                                                                                                             | 8 并发    | **在飞表自摘以城市键**：任务尾 `inflight_map.remove(&city_task)` 用城市名而非任务身份；force 分支先 `remove+abort` 旧任务再 `insert` 新任务，若旧任务已越过最后一个 `await`（abort 不生效）则删掉**新任务条目** → 去抖短暂失效、`Quit` 统一 abort 漏掉在飞任务（`evt_tx` 克隆推迟通道闭合）。窗口窄、后果有界                                                                                                                                                                                                                                                                                                                                                                                                                      | 自摘改按任务身份（`JoinHandle::id()`）或改 `JoinSet`                                                                                                 | 新增                    | 天气服务 / 接口层      |
| 6    | P3   | accel-app/src/window.rs:439-464（调用点 :431,457,462）                                                                                                                                                                                     | 9 性能    | **`page_margins()` 每帧多次解析**（`content_page_rect`/`content_left_inset`/`page_inner_margin` 各一次）——A006 #10 缓存未覆盖此路径                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | 纳入 `theme::cached`（键 `page_margin`）                                                                                                             | 遗留（#10）             | 性能                   |
| 7    | P3   | accel-app/src/pages/countdown.rs:119,170                                                                                                                                                                                                   | 9 性能    | **每帧重算农历派生**（`next_spring_festival` 转换循环 + `year_chips` 重建 BTreeMap/遍历两年规则/节气取表），输入为日粒度                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 以 `now.date()` 为键缓存或仅日期变化时重算                                                                                                           | 新增                    | GUI 面板 / 性能        |
| 8    | P3   | accel-app/src/theme.rs:218-233,265-284                                                                                                                                                                                                     | 2/9       | **`color32_at` 缓存键不含兜底色**：当前 23 处调用各 key 的 `fallback_gray` 唯一（已全量核对）→ 当前无误；将来同 key 不同兜底则首值固化 → 静默错色                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | 键改 `format!("{key}#{fallback_gray}")` 或加调试断言                                                                                                 | 新增                    | 防御性                 |
| 9    | P3   | accel-core/src/weather.rs:348-350 ↔ config/static/base.json:32                                                                                                                                                                             | 12 配置   | **TTL 双源未闭环**：`DEFAULT_CACHE_TTL=1800` 与 token `weather_cache_ttl=1800` 同值两处，token 变更后 `custom()` 漂移                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | 移除该常量，由调用方注入 ttl                                                                                                                         | 遗留（#21）             | 天气服务 / 配置体系    |
| 10   | P3   | accel-core/src/static_config.rs:82,114 ＋ data/world_cities.rs:16,50-51 ＋ data/weather_codes.rs:58 ＋ settings.rs:26-48                                                                                                                   | 5/4/6     | **死代码/死字段/重复实现/悬空注释**：`ui_f64`、`ui_nested_f64` 全仓零调用；`WorldCity.region` 仅反序列化无读取；`weather_codes::unknown()` 生产零调用（仅 `parity.rs:703` 与自身单测）；`CountdownTarget::parse_at` 与 `parse_date_text` 函数体逐行相同；`world_cities.rs:50-51` 悬空 `///`（原 `coords_of` 描述）挂到下方测试模块                                                                                                                                                                                                                                                                                                                                                                                                 | 逐项删除/接线；`parse_at` 委托 `parse_date_text`；删悬空注释                                                                                         | 新增                    | 跨模块                 |
| 11   | P3   | README.md:107,159 ＋ w.study.md:35 ＋ accel-core/src/interface.rs:261,263,295,1079 ＋ data/world_cities.rs:54 ＋ data/cities.rs:65,67 ＋ lib.rs:27 ＋ bin/render_probe.rs:320 ＋ window.rs:838 ＋ bus.rs:306 ＋ accel-app/Cargo.toml:45,48 | 6 文档    | **FIX006 改动未同步的下游文档/注释族**：①`README.md:159` 称天气覆盖「国内外 **50** 个主要城市（`world_cities.json`）」，实为 **17 城**（`interface.rs:150-154` → `data::cities`）；②`README.md:107`/`w.study.md:35`/`interface.rs:261,263,295,1079`/`world_cities.rs:54`/`cities.rs:65,67` 仍称「统一城市表/共用同一城市源/单源不双轨」，与 FIX006.23 的职责分离自相矛盾；③`lib.rs:27`「三静态表」与 `data/mod.rs:2`「四表」不一致；④`render_probe.rs:320` 仍写「峰在面内侧 ~1.3px」；⑤`window.rs:838` 仍称「管线失败降级纯色背板」；⑥`bus.rs:306` 称 `drain` 返回值「帧计数/节奏探针用」而唯一调用方 `window.rs:72` 直接丢弃；⑦`accel-app/Cargo.toml:45,48` 仍写「PL011 占位：仅依赖 core」且列 `rodio`（实属 accel-core）        | 逐条更正（并入一次文档清扫）；「已完成」断言须与产物一致                                                                                             | 遗留（#13/#16/#23/#7）  | 文档                   |
| 12   | P3   | accel-core/tests/parity.rs:595-630                                                                                                                                                                                                         | 10 可测性 | **夹具计数断言仅半程**：10 键中 `n_cities/n_tz/n_codes` 与真实表 `assert_eq!`，其余 7 键仅断言 `>0` → 数值漂移不被捕获                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | 补与夹具数组长度/实测值的 `assert_eq!` 对账                                                                                                          | 遗留（#26）             | 测试                   |
| 13   | P3   | accel-app/src/bus.rs:173-180                                                                                                                                                                                                               | 10/13     | **副作用线程创建失败被 `.ok()` 吞掉**且不记日志（线程缺席时仅靠 send 失败侧记 error，信息不足）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `if let Err(e) = …spawn(…) { tracing::error!(…) }`                                                                                                   | 新增                    | 托盘与音频             |
| 14   | P3   | accel-app/src/main.rs:35-38                                                                                                                                                                                                                | 2 防御性  | `1000 * secs / tick`（`tick = token clock_tick_ms`）在 token=0 时**除零 panic**；当前 token=100 不可达（**需验证**）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | `tick.max(1)` 钳制                                                                                                                                   | 新增                    | 探针 / 配置体系        |
| 15 ★ | P3   | accel-app/src/logging.rs:22 ↔ accel-core/src/interface.rs:88-93（AGENTS「现役用户配置在 rs/config/user_config.json」表述）                                                                                                                 | 9/6       | **日志与配置路径基准不一致**：日志目录为 **CWD 相对**（`logs`），配置路径为 **exe 相对**（`exe_dir/config/user_config.json`）；`cargo run`（CWD=`rs/`）下配置落 `rs/target/debug/config/` 而非 `rs/config/`，与 AGENTS 表述存在张力                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | 统一基准（均取 exe 相对，或均取项目根相对）；AGENTS 表述同步                                                                                         | 新增                    | 日志 / 配置体系 / 文档 |
| 16 ★ | P3   | accel-core/src/weather.rs:207,231-249                                                                                                                                                                                                      | 2 防御性  | **`weather_code` 非标量宽松容错**：`weather_code` 为数组/对象时 Rust 返「未知」并成功，Python 对照 `dict.get(list)` 会抛 TypeError 走失败路径（口径不一致）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | 补类型校验：非整数码 → `WeatherErr::Parse`（与 Python 失败语义对齐）                                                                                 | 新增                    | 天气服务               |

### 二、参考级观察项（记录不修；含回落理由）

> 本节仅列**经用户复核后仍维持观察级**的 9 条；另 **2 条已提升为 P3**（见上表 #15–#16 ★），已同步定案豁免清单。

| 文件:行号                                                                                                                            | 描述                                                                       | 回落理由                                                                            |
| ------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| accel-app/src/nav.rs:31,38-45,88,119-130,202-247、widgets/{ring,slider,chip}.rs、各页 `add_space(4/8/12/16)`、window.rs:340 浮窗锚点 | 派生局部几何/间距字面量                                                    | 绘制几何细节参数，无调参诉求（历轮豁免延续；应 token 化项已落地）                   |
| accel-app/src/glass/shader.rs:61-72,95-131,221-225、surface.rs:31-34、theme.rs:211,238,277                                           | shader 材质算法常量 / `to_bytes` 断言 / GlassSurface 默认值 / 键损坏兜底色 | 有注释依据 + 单测锚定 + 键齐备时不可达（永久豁免）                                  |
| accel-app/src/glass/surface.rs:105,117,178,185,192-202                                                                               | 注册表六方法生产零调用                                                     | A006 #14 定案「测试即契约」保留并就地登记理由                                       |
| accel-core/src/audio.rs:20-31,52,59-60                                                                                               | `amplify(0.2)`／静音段 44.1kHz 单声道／懒初始化持锁探测设备                | 有注释依据的音频参数；单次点火无可达性能危害                                        |
| accel-core/src/util/file_io.rs:37-41                                                                                                 | 不存在路径仅词法规范化，不解析符号链接 → 理论可经 symlink 越白名单写       | 配置路径受控、无用户可控写入面（A005 已登记设计，**需验证**）——本轮定案**条件豁免** |
| accel-app/src/bin/render_probe.rs:13-15                                                                                              | 断言阈值 12／60／BG_ALPHA_RANGE                                            | 有注释依据的实测基线                                                                |
| accel-core/src/weather.rs:338-339、alarm.rs:563-571、accel-app/src/pages/countdown.rs:55                                             | 固定 API base（SSRF 防线组成部分）／`quick_target` 中文标签／24h 校验常量  | 构造期固定 base 有注释依据；UI 文案与 UX 规则无调参诉求                             |
| z.plan.md:170/177、171/178、172/179                                                                                                  | 豁免清单 A005 与 A006 同源条目重叠                                         | 归拢说明已声明「多轮去重 + 留印」口径，保留各轮日期留档，无实际危害                 |
| w.study.md:46、y.problems.md:18-19,21-24、z.plan.md:948,1028                                                                         | 「三数据表…+world_cities」表述瑕疵／行内自引用／总纲仍列 `egui_extras`     | 表述瑕疵 + 历史 spec 漂移（A005 已豁免）                                            |

### 三、亮点

- **配置对账机器化通过**：`.temp/a007_token_crosscheck.ps1` 全量核对 `scale/layout/radius/colors` 与 `base.json` 引用键 —— **零缺键**（唯一 `no_such_key` 为负例测试）、**零死键**（`nav_pill_*` 经 `nav.rs` 局部 `nav_token()` 消费、`quick_alarm_minutes` 走 JSON 直读、`primary`/`page_margin` 走 pointer）。
- **夹具完整性实测**：`manifest.json` **sha256 6/6** 与 **counts 10/10** 与实测一致（`config_dirty_cases=22`、`n_codes=28`、`n_samples=61` 等逐项吻合）。
- **CI 体系同源**：`rs/ci.ps1` 与 `.github/workflows/rs-ci.yml` 关卡 4 命令文本逐字一致且均判退出码；四关卡（fmt / clippy `-D warnings` / test / 依赖树零 egui）与提交时实测一致。
- **注释房规 53/53**：全仓 `.rs` 文件模块头 + 函数 `///` + 文件尾说明区齐备。
- **架构不变量机器化 + 依赖收敛**：core 依赖树零 egui 由 CI 强制；`windows` 无未用 feature；双 bin 经 `default-run` 消歧。
- **上轮增量落地率高**：30 项中 16 项完整在位、14 项为覆盖面/表述缺口，仅 2 项属真实新缺陷（P1×2）、1 项为处置表述不准（P2）；无一项回退到修复前状态。

---

## UIR 界面推倒重塑执行纪要（2026-10-23，V0.6.1.0；补录于 A008 归档时）

> 缘由：A007 修复收口后用户发起 UI 修复评估，定案「方案 C 推倒重来，不受原设计约束」；一阶段（玻璃框架内 Dock/表盘重塑）执行中被用户否决——「现在的界面就和屎一样……不要在意以前的设定，什么玻璃……我要的是一个人机交互看上去没问题的界面」→ 二阶段全盘去玻璃，改用实心桌面应用语法。
> 定案：「Calm Instrument」实心体系——暗底单色板（window #171A21/侧栏 #12141B/卡片 #1F232E/品牌金 #E4B36A 唯一强调色）+ 左侧栏导航 + 五页重排 + 零透明零 shader；eframe 渲染器 wgpu→glow。任务清单 UIR.1-8（x.progress.md，全勾选）。
> 拆除面：src/glass/{mod,painter,shader,surface}.rs、bin/render_probe.rs、platform/acrylic.rs、nav.rs、widgets/{dock,ring}.rs；wgpu/egui-wgpu 依赖移除（GPU 黑窗面与 exe 体积同步收敛）。
> 新增面：widgets/{digits,icons,icon_button,switch}（等宽数字位槽宽制根治 y.problems#12 Bahnschrift 走秒抖动；矢量图标库零字体依赖）、ACCELWORLD_UI_SHOT 真窗截图探针、FrontendCommand::SetWindowGeometry 窗口几何记忆契约、DWM 标题栏钉色。
> 验证：四关卡 ALL_GREEN + 测试 180 项 + 真窗探针 exit 0 + 截图六帧自检；提交 a60cc09（39 文件，+2502/-3527）。
> 遗留：本轮 A008 审计接续体检（浅色主题失效/Tick 饿死等 19 条）；PrintWindow 截图底部白条判定为采集伪影（DWM 阴影 alpha 丢失），待真机复核。

## 附录 A008：全量代码审计报告（第 8 轮，Rust 侧第 4 轮，2026-10-23）

> 范围：`rs/` 双 crate 全部 71 个源文件 + 4 份静态配置 + Cargo 清单×3 + 工具链与 CI（rs/ci.ps1、rs-ci.yml）+ fixtures + 根文档九件；`.archived/`、`rs/target/`、`.temp/` 排除。
> 方式：只读审计。主会话亲做 FIX007 回归复核（grep + git show 双口径）并对全部 P1/P2 条目逐一亲核确证；core 业务／app 呈现／工程与文档三路并行全文通读后主会话合并去重（跨组同根因合并：几何解析、UIR 注释清扫等）。本轮为 UIR 界面推倒重塑（a60cc09）后的首轮全量审计，重点为全新 UI 代码。
> 状态：✅ 修复完成（2026-10-24，FIX008 全 19 条 + 收尾落地——四关卡 ALL_GREEN + 测试 185 通过（app 57 + bin 1 + core 107 + parity 20）+ 真窗 fps 探针 55/6s + 截图六帧自检；反向验收 `.temp/verify_fix008_accept.md`；FIX008.2 经用户定案**仅深色**——浅色体系整体删除属产品定案非回退，ThemePref 配置域保留存档）

### 零、上轮（FIX007，提交 c914b74，经 UIR 重写后）修复复核清单

**16 项 P 级修复全部在位，零回退**（grep + git show 双口径；UIR 对修复语义的平移——退出存档/冷启动天气/命令待发队列/cfg 分档——逐项核对无丢失）：

| 上轮条目                                                                                                                             | 现状                | 证据                                                                                                                                                                                                                                         |
| ------------------------------------------------------------------------------------------------------------------------------------ | ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| gen_id 计数+椒盐 / world_pins 城市名权威域 / 在飞表替换标记协议 / TTL 单源 / weather_code 容器 Parse / 路径基准 exe_dir / 死代码五项 | ✅ 仍在             | alarm.rs:382-399（3 条反向验收单测）；settings.rs:260-269 + interface 名域 + 夹具同步；interface.rs:609-663；weather.rs:340-357；weather.rs:207-213；util/paths.rs + interface.rs:90 + logging.rs:24；core 全域 rg glass/acrylic/wgpu 零命中 |
| color32_at 键含兜底 / cached_by_date 按日缓存 / tick 钳制 / 线程失败留痕 / 夹具计数全 assert_eq! / 非 Windows 桩 / 文档清扫          | ✅ 仍在             | theme.rs:71（`{key}#{fallback_gray}`+单测）；countdown.rs:44-61,135,277；main.rs:52；bus.rs:175-184；parity.rs 72 处 assert_eq!；acrylic.rs 整文件已删；文档七处已清（残留见 #6）                                                            |
| ——（非修复项发现）                                                                                                                   | ⚠️ UIR 丢失既有能力 | 旧版浅色主题消费 panel_light 等四键，UIR 重写后 light_visuals 读深色键 → 本轮 #2（新增，非 FIX007 回退）                                                                                                                                     |

### 一、P0–P3 修复清单（P0 无；共 19 条 = P1×2 + P2×3 + P3×14）

> 性质：遗留 = 历轮已列未修；新增 = 本轮新发现。★ = 本轮观察项经用户复核提升。

| #    | 级别 | 文件:行号                                                                                                                                                                               | 类型  | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | 建议                                                                                                                                                                                             | 性质                     | 影响面              |
| ---- | ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------ | ------------------- |
| 1    | P1   | accel-core/src/interface.rs:429-431 ＋ accel-app/src/widgets/slider.rs:60-71 ＋ pages/clock.rs:28,127                                                                                   | 1/8   | **Tick 饿死：拖动倍率滑杆时时钟走秒冻结**。主循环 `loop { sleep(period); select! }` 的 sleep 每轮重建，命令分支每轮优先；滑杆拖动期每帧一发 SetRate（约 16ms < tick 100ms）→ Tick 持续缺位，时钟页 hero 时间纯 Tick 驱动。确定性复现：按住滑杆拖动 1 秒以上走秒冻结，松手恢复                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | core 侧改 `tokio::time::interval`（或对既有 deadline sleep_until）；app 侧无需动                                                                                                                 | 新增                     | 时间膨胀显示/接口层 |
| 2    | P1   | accel-app/src/theme.rs:229-268 ＋ config/static/ui.json ＋ pages/alarm.rs:58 ＋ window.rs:92                                                                                            | 1/12  | **浅色主题完全失效**：light_visuals 与 dark_visuals 读同一套深色键（仅兜底灰不同而键恒存在兜底不可达）→ 切「浅色」无任何变化（确定性）；ui.json colors 单板全深色，7 键（panel_dark/window_dark/selection_dark/panel_light/window_light/bg_light/text_light）全仓零消费（rg 实证）；alarm.rs:58 无条件用 bg_dark、window.rs:92 标题栏恒钉深色为同根因症状                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | 定案二选一：①恢复双主题（light_visuals 改读浅色键 + ink()/color32_at 增模式维度 + 标题栏钉色随主题）；②定案仅深色（删 7 死键 + 删浅色分支 + 设置项收敛）。顺带归位 alarm.rs:58 为 on_accent 语义 | 新增（UIR 丢失既有能力） | GUI 面板/配置体系   |
| 3    | P2   | accel-core/src/interface.rs:626-640（消费方 window.rs:818-830）                                                                                                                         | 2     | **窗口几何存档解析接受 NaN/inf/非正宽高**：`f32::from_str` 接受 "NaN"/"inf"/"1e30"，无 is_finite、无 w/h>0 校验，set_window_geometry 将原文落盘；user_config.json 用户可手编 → 启动恢复把非法四元组直达 with_position/with_inner_size                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | 解析后四值 is_finite() 且 w/h>0（可加屏幕域钳制），存档规范化                                                                                                                                    | 新增（UIR.7 引入）       | 配置体系/GUI        |
| 4    | P2   | accel-core/src/interface.rs:502-533                                                                                                                                                     | 11/13 | **闹钟四命令失败零回推**：AddAlarm/RemoveAlarm/ReplaceAlarm/ToggleAlarm 失败路径无任何事件；同文件 SetRate 失败有 RateRejected（A005 #19 定案）、SetWeatherCity（:534-536）恒回推——同文件两套口径，用户操作被静默吞掉                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | 失败也回推 AlarmsChanged（现值）或引入拒绝事件，与 RateRejected 对齐                                                                                                                             | 新增                     | 闹钟服务/接口层     |
| 5    | P2   | accel-app/src/pages/weather.rs:78-84（:73 vs :231 自相矛盾）                                                                                                                            | 1/6   | **天气现象图标恒为云**：hero 图标硬编码 Icon::Cloud，WeatherData.icon 与 weather_code 在 app 侧零消费——雨/雪/晴显示完全相同（确定性）；:73 注释与 :231 说明区口径矛盾；icons.rs 无雨雪等图标                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | 按 weather_code 映射矢量图标（扩 icons.rs）或恢复消费 icon 字段，统一两处口径                                                                                                                    | 新增                     | GUI 面板            |
| 6    | P3   | 多处（合并，同根因＝UIR 未同步周边文本）                                                                                                                                                | 6     | **UIR 残留失实注释与文档成片清扫**。代码侧：lib.rs:2（已删的 render_probe）；window.rs:1118-1143 说明区成片失效（透明 viewport/wgpu alpha/Acrylic/玻璃面注册/glass_lift/glass.gl_lift/ui.json field.*，其中「几何恢复未做」与 UIR.7 已实现直接冲突）；pages/mod.rs:113（nav.rs 已删）；icons.rs:330；main.rs:21/74/77；slider.rs:1-2；icon_button.rs:2；chip.rs:3（称上限 200，:20 实为 240）；theme.rs:2；accel-app/Cargo.toml:7-10,41-43（description「玻璃渲染」/双 bin default-run 消歧/wgpu 依赖注释）；interface.rs:667-668＋types.rs:190-194（命令「16 变体」实为 17，「协议 v1 不再变动」未登记 SetWindowGeometry）。文档侧：**x.progress.md:45-46 现役速查节仍列 `--bin render_probe`（确定性跑不通）**；x.progress.md:5（「待提交」失实）与 :6（wgpu 未清）；README.md:70-71（代码块重复两份）；w.study.md:4（注记称 3.7 留档作废，:127 实为重写现役）；y.problems.md:22,94-95（#10 称「当前无几何恢复需求」失实） | 一次清扫收口；✅ 断言与产物一致                                                                                                                                                                  | 新增                     | 文档/跨模块         |
| 7    | P3   | theme.rs:50-52 ＋ window.rs:31/477/561 ＋ tools/clock.rs:23 ＋ widgets/switch.rs:8-32 ＋ pages/alarm.rs:119-150 ＋ widgets/chip.rs:20 ＋ pages/countdown.rs:290 ＋ interface.rs:159-167 | 4/5   | **死代码与空耗（合并）**：Theme::mode() 零调用；AppHandle.theme 只写不读；fmt_percent 零生产调用（遗留）；switch::show 生产零调用而 alarm.rs 内联逐行复刻同一开关（注释自证）；chip.rs id 死参＋countdown.rs:290 每帧 format! 空耗；fetch_weather 七域契约遗留零调用（错误策略与总线双轨）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | 逐项删除/接线：alarm 行卡改调 switch::show 或删 switch.rs；删 fetch_weather 与死参                                                                                                               | 新增（fmt_percent 遗留） | GUI 面板/接口层     |
| 8    | P3   | window.rs:822-831 ＋ pages/weather.rs:190、countdown.rs:188、world.rs:37                                                                                                                | 2     | **窗口无最小尺寸下限，页内减法布局可为负宽**：无 with_min_inner_size，缩到极小时 bar_w/card_w/tile_w 变负构造倒置 Rect（tessellator 行为需验证，预计退化绘制不 panic，布局破损）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | min_inner_size 入 token 设下限；页内宽度 max(0) 钳制                                                                                                                                             | 新增                     | GUI 面板            |
| 9    | P3   | accel-core/src/weather.rs:64-84                                                                                                                                                         | 2/6   | hourly/daily「键存在但容器错型」被静默按缺失处理（`hourly:"x"` → 空序列无 Err 无日志），与 :64-65 注释承诺（键存在则全严校验）相反                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 区分 is_some 时错型返 SeriesMissing，或修正注释                                                                                                                                                  | 新增                     | 天气服务            |
| 10   | P3   | accel-core/src/weather.rs:383,391,399                                                                                                                                                   | 8/13  | 同一缓存锁三种中毒策略并存：force 清键 expect（panic）/写缓存静默跳过/读缓存 expect                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | 统一为 expect（中毒属不可恢复编程错误）                                                                                                                                                          | 新增                     | 天气服务            |
| 11   | P3   | accel-core/src/util/file_io.rs:17-19 ↔ util/paths.rs:9-14                                                                                                                               | 4     | 写白名单 exe 基准双轨残余：allowed_roots 自行 current_exe 推导（失败丢根）未复用 FIX007.15 的 exe_dir（失败回退 "."），语义分叉                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | allowed_roots 改调 exe_dir，回归写白名单单测                                                                                                                                                     | 新增                     | 配置体系            |
| 12   | P3   | accel-app/src/window.rs:753-777                                                                                                                                                         | 13/10 | DWM 钉色失败完全静默（双 `let _ =`）：Win10 <22000 不支持该属性恒失败，标题栏不同色且无日志；与托盘/热键降级有 warn 的纪律不一                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | 失败记一次（去抖）warn/debug                                                                                                                                                                     | 新增                     | GUI 面板/日志       |
| 13   | P3   | accel-app/src/pages/alarm.rs:82-94                                                                                                                                                      | 10/13 | 闹钟自定义添加：非法时间点击即发 AddAlarm 并无条件清空草稿，UI 零反馈（core 侧仅 warn 日志）；对照 countdown.rs:340-342 同场景有内联红字校验——一处有反馈一处静默（并放大 #4 静默面）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | client 侧校验 HH:MM 或失败不清草稿/显示错误                                                                                                                                                      | 遗留                     | GUI 面板            |
| 14   | P3   | accel-core/src/interface.rs:354-362                                                                                                                                                     | 10    | remove_countdown_target 不存在时静默返 false；对照 remove_world_city（:286-295）有 info 日志                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | 补同款日志                                                                                                                                                                                       | 新增                     | 接口层              |
| 15   | P3   | accel-core/src/interface.rs:697-702 ＋ settings.rs:306-311                                                                                                                              | 10    | 单元测试临时目录无 RAII 清理（断言失败即残留 %TEMP%）；对照 parity.rs:490-510 SandboxDir 已确立 RAII 标准                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | 照搬 SandboxDir 模式                                                                                                                                                                             | 新增                     | 测试                |
| 16   | P3   | accel-app/src/pages/weather.rs:8 vs :27                                                                                                                                                 | 1/6   | 温度曲线注释称「平线居中」，公式实际把等温序列画在底缘（ratio=0 → y=height）；单点分支才居中；测试未覆盖平线                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | 改公式（平线取中）或改注释，以设计意图为准                                                                                                                                                       | 新增                     | GUI 面板            |
| 17   | P3   | accel-core/src/alarm.rs:77,375                                                                                                                                                          | 6     | `Clock::now` 与 `default_true` 缺 `///` 文档注释（房规每函数必备）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 各补一行中文 ///                                                                                                                                                                                 | 新增                     | 规范                |
| 18   | P3   | accel-app/src/platform/tray.rs:88                                                                                                                                                       | 9     | 托盘倍率菜单每秒无条件 set_text（tooltip 有未变化跳过，菜单文本无同款镜像）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | 镜像上次倍率文本跳过                                                                                                                                                                             | 遗留                     | 托盘与音频          |
| 19 ★ | P3   | accel-app/src/bus.rs:142                                                                                                                                                                | 12    | Tick 未到的重绘回退 `unwrap_or(100)` 字面量与 clock_tick_ms token 同值双源                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | 改读 `Static::get().base_i64("clock_tick_ms")`                                                                                                                                                   | 新增（★本轮提升）        | 配置体系            |

### 二、参考级观察项（18 条经用户复核处置：2 条提升为 #19 与 #6 内 Cargo.toml 版本注释；2 条由归档动作即时消解——z.plan 补 UIR 纪要、豁免清单清理陈旧条目；余 14 条定案永久豁免，见「审计观察项豁免定案清单」2026-10-23 行）

### 三、亮点

- **FIX007 零回退**：上轮 16 项修复经 UIR 大面积重写后 100% 在位（grep＋git show 双口径），语义平移核查无丢失。
- **配置对账全绿**：base.json 26 顶层键零死键、app 消费键零缺键；夹具 sha256 6/6＋counts 10/10 实测相符；world_cities 50 城名唯一、默认八城全存在；默认值无双处漂移。
- **UIR 删除面完整**：glass/acrylic/wgpu/render_probe/nav/ring 在代码层零残留（残留仅注释层，见 #6）；core 侧零 UIR 污染。
- **CI 同源有效**：ci.ps1 与 rs-ci.yml 四关卡逐字一致且全部可跑；AGENTS「运行与验证」命令除速查节一处残留外均有效。
- **UIR 新基建单测锚定**：等宽数字位/矢量图标/按日缓存/几何解析均有就近测试。

---

## 附录 A009：全量代码审计报告（第 9 轮，Rust 侧第 5 轮，2026-10-24）

> 范围：`rs/` 双 crate 49 个源文件 + 4 份静态配置 + Cargo 清单×3 + CI + fixtures + 根文档九件；`.archived/`、`rs/target/`、`.temp/` 排除。
> 方式：只读审计。主会话亲做 A008 回归复核（grep 19/19 + git show fd04683 双口径）并对全部 P2 逐一亲核确证（platform 桩枚举/from_draft 透传/README 五处均代码层实证）；core 业务／app 呈现／工程与文档三路并行全文通读后主会话合并去重（同根因合并：文档清扫漏网族、死键族、ThemePref 悬空族）。本轮为 FIX008（V0.6.1.1）之后的体检轮，重点为 FIX008 新增代码与其文档同步盲区。
> 修复实证补录（2026-10-24，FIX009 执行期）：#6「需验证」项落地为确定性结论——**winit 对 with_inner_size 创建期不施加 with_min_inner_size**（tiny-geo 真窗探针：旧 100×100 存档修复前原样创建 125px 窄窗），恢复侧新增 clamped_restore_geometry 钳制后 650×525（520×420 逻辑点 @1.25 DPI）；该行为已记入 window.rs 代码注释与单测。
> 状态：✅ 修复完成（2026-10-24，FIX009 全 20 条 + 收尾落地——四关卡 ALL_GREEN + 测试 187 通过（app 58 + bin 1 + core 108 + parity 20）+ 真窗 fps 探针 60/6s + 截图六帧 + 旧小存档钳制真窗实证（winit 创建期不施加 min_inner_size——恢复侧 clamped_restore_geometry 钳制，tiny-geo 探针前后 125x125→650x525）；反向验收 `.temp/verify_fix009_accept.md`）

### 零、上轮修复复核清单（FIX008，提交 fd04683）

**19 条 P 级修复全部在位，零行为回退**（主会话 grep 19/19 + 三路 agent git show 补盲区；FIX008 新增 tick 并发逻辑专项逐行审未发现确定性缺陷）：

| 上轮条目                                                                                                                                                                                                       | 现状                        | 证据                                                                                                                                                                                                                                                                                                                                                          |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tick 绝对截止时间 / 仅深色定案 / 几何解析防御 / 闹钟恒回推 / 图标随码 / 死代码 / 最小窗口 / 容器错型 / 锁统一 / exe_dir / DWM 留痕 / valid_hhmm / 倒计时日志 / RAII / 平线取中 / 补 /// / 托盘镜像 / bus token | ✅ 全部在位                 | interface.rs:420-433（tick_sleep+reset）；theme.rs 无 light_visuals/Theme、ui.json 无 _light/_dark；parse+canonical+单测；四分支无条件回推；icon_for_code+16 变体；switch.rs 已删等 rg 零命中；window_min_*+三页 clamp；BadType；三处 expect；file_io:19；WARNED 去抖；valid_hhmm；info 日志；SandboxDir×2；flat ratio；///×2；last_rate_text；bus token+测试 |
| UIR 残留清扫（#6）                                                                                                                                                                                             | ⚠️ 清扫面漏网（非行为回退） | 漏网处见下表 #1/#4/#20——FIX008 #2/#6/#15 任务文本未覆盖 platform/mod.rs 桩、window.rs 测试目录、README 特性/使用说明节、w.study 3.7 正文、m.milestone 规划节                                                                                                                                                                                                  |

### 一、P0–P3 修复清单（P0/P1 无；共 20 条 = P2×3 + P3×17）

> 性质：遗留 = 历轮已列未修；新增 = 本轮新发现（含 FIX008 清扫面漏网）。

| #   | 级别 | 文件:行号                                                                 | 类型   | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 建议                                                                                                                     | 性质                           | 影响面            |
| --- | ---- | ------------------------------------------------------------------------- | ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------ | ----------------- |
| 1   | P2   | accel-app/src/platform/mod.rs:47-51（对照 window.rs:588-593）             | 5/6/1  | **非 Windows 热键桩 HotkeyKind 仍含 Theme 变体**：桩枚举三变体而 hotkey_action 仅 match Save/Quit 两臂 → 非 Windows 目标编译 E0004 non-exhaustive（确定性）；桩头注「同接口零分叉」与 hotkey.rs 说明区前提失实                                                                                                                                                                                                                                                                                 | 桩删 Theme 对齐两键；订正两处表述                                                                                        | 新增（FIX008 漏网）            | 跨模块/构建       |
| 2   | P2   | accel-core/src/alarm.rs:150-168（对照 :217）                              | 2/13/6 | **from_draft 不规范化 repeat_days**：注释自称「规范化」实未做（对照 from_json_value 有 normalize_repeat_days）——总线 AddAlarm 带 `[9]` 落盘成功后 `contains(weekday 0-6)` 永假，闹钟每周静默不响且持久保留（总线是协议边界，手编/上游缺陷即触发）                                                                                                                                                                                                                                              | from_draft 内联 normalize（拆 normalize_i64_days 共用）；订正注释                                                        | 新增（PL012 既有形态首轮发现） | 闹钟服务          |
| 3   | P2   | README.md:31,38,39,80,86                                                  | 6      | **README 三态主题/Ctrl+T 失实组（5 处）**：「深浅两套实心主题」「三态主题…Ctrl+T 循环」「全局热键（…/Ctrl+T 主题）」「切换主题：设置浮窗选择 跟随系统/浅色/深色…实时切换」「Ctrl+T 主题循环」——与仅深色定案确定性矛盾，照文档操作 Ctrl+T 无效                                                                                                                                                                                                                                                  | 五处改仅深色口径；将「README 特性/使用说明/项目结构三节 + w.study 3.7 + m.milestone 规划节」列为 UI 行为变更固定连带清单 | 新增（fd04683 文档同步盲区）   | 文档              |
| 4   | P3   | 多处（合并）                                                              | 6      | **文档清扫漏网族**：w.study.md:130-132（深浅两套/含 switch/钉色随主题，:4 自称现役口径）；README.md:90-91,152（配置/日志路径旧基准——FIX007.15 后为 exe 同目录）、:114（含 switch）、:112（src 列表缺 lib.rs）；m.milestone.md:285（「后续版本」节仍列浅色校准，与定案矛盾）；x.progress.md:5（状态行滞后一轮）；icons.rs:6,403（Dock 字样）；window.rs:631（Acrylic 口径）；window.rs:869（Monospace 槽位序号失实）；bus.rs:48（SetTheme 乐观更新注释失实）+ :124（ConfigSaved(_ok) 命名噪音） | 并入一次清扫                                                                                                             | 新增                           | 文档              |
| 5   | P3   | accel-core/src/interface.rs:506-539                                       | 13/11  | 闹钟四分支 `let _ = save_config_now()` 吞落盘失败且不回推 ConfigSaved(false)——同文件其余 12 个写命令均回推；落盘失败时 UI 看似成功、重启丢失                                                                                                                                                                                                                                                                                                                                                   | ok && saved 一并回推 ConfigSaved                                                                                         | 新增                           | 闹钟服务/接口层   |
| 6   | P3   | accel-core/src/interface.rs:650                                           | 2      | 几何存档无上限（1e38 有限值入档直达 with_inner_size）；存档值 < window_min_* 时 winit 是否创建即钳制**需真机验证**——若不钳，旧存档首帧仍可塌负宽                                                                                                                                                                                                                                                                                                                                               | core 补上限域或恢复侧 clamp；真机验证并存行为                                                                            | 新增（A008 #3 延伸）           | 配置体系/GUI      |
| 7   | P3   | accel-core/src/interface.rs:597-601（对照 :584-594）                      | 8/13   | tick 分支 evt_tx.send 失败 break 不置 sd_tx、不 abort 在飞任务（与 Quit 收尾不对称）→「事件通道先关」路径下闹钟调度永续轮询；产品内同生命周期影响小                                                                                                                                                                                                                                                                                                                                            | break 前复用同一收尾块                                                                                                   | 新增（FIX008 前同形态）        | 接口层            |
| 8   | P3   | accel-core/src/interface.rs:338 ↔ settings.rs:45                          | 4      | 倒计时落盘时间格式内联与 format_date_text 单源逐字符同逻辑（FIX007.10 已收敛 parse 侧）                                                                                                                                                                                                                                                                                                                                                                                                        | 改调 format_date_text                                                                                                    | 新增                           | 跨模块            |
| 9   | P3   | accel-core/src/interface.rs:159,182,229,238,250 ＋ weather.rs:261,264-277 | 5      | 零调用契约 API 组：get_weather_refresh_interval_ms/get_timezone_options/get_alarm/get_max_alarms/get_world_cities 仅自测试消费；format_weather_info+WEATHER_FAIL_TEXT 仅 parity 消费（A005 #12 只读直取后的悬空面，fetch_weather 先例已删）                                                                                                                                                                                                                                                    | 删除或登记「契约形态保留」说明                                                                                           | 新增                           | 接口层            |
| 10  | P3   | accel-core/src/weather.rs:417-424                                         | 3      | URL `forecast_days=7`/`forecast_hours=24` 字面量业务参数，base.json weather_* 域缺席（该进配置未进）                                                                                                                                                                                                                                                                                                                                                                                           | token 化                                                                                                                 | 新增                           | 天气服务/配置体系 |
| 11  | P3   | accel-core/src/static_config.rs:109                                       | 6      | 说明区仍列「bool」访问器（A005 #15 已删），与正文自相矛盾                                                                                                                                                                                                                                                                                                                                                                                                                                      | 删该词                                                                                                                   | 新增                           | 文档（源码注释）  |
| 12  | P3   | accel-core/src/alarm.rs:418                                               | 6      | AlarmManager.alarms 内部列表 pub 裸暴露（crate 外可直写绕过上限/去重）                                                                                                                                                                                                                                                                                                                                                                                                                         | pub(crate) 或补 list() 读取器                                                                                            | 新增                           | 闹钟服务          |
| 13  | P3   | rs/crates/accel-app/Cargo.toml:16（说明区 :40）                           | 12     | pollster 声明依赖全 crate 零源引用（UIR 拆 wgpu 残留）                                                                                                                                                                                                                                                                                                                                                                                                                                         | 删依赖行+说明区同步                                                                                                      | 新增                           | 配置体系          |
| 14  | P3   | rs/config/static/ui.json:17 + layout.chip_size                            | 12     | scale.tiny 死键（font_size 消费面 12 键实测，tiny 零命中——历轮死键承诺面仅 colors 域与 base.json 顶层）；chip_size w=116 槽半死（chip 宽自适应只取 h）                                                                                                                                                                                                                                                                                                                                         | 删 tiny；chip_size 改单值或登记                                                                                          | 新增                           | 配置体系          |
| 15  | P3   | accel-app/src/theme.rs:84 + ui.json colors.info                           | 5      | Ink.info 字段装载后全 crate 零读取（原消费方「降水概率」展示随 UIR 移除；注释仍写降水概率）                                                                                                                                                                                                                                                                                                                                                                                                    | 删字段+键，或接线天气要素行                                                                                              | 新增                           | GUI/配置体系      |
| 16  | P3   | accel-app/src/pages/world.rs:21                                           | 3      | 昼夜判定 `(6..18)` 业务阈值字面量未走配置                                                                                                                                                                                                                                                                                                                                                                                                                                                      | token 化或注释登记「纯展示启发式」                                                                                       | 新增（UIR 平移）               | GUI/配置体系      |
| 17  | P3   | accel-app/src/widgets/icons.rs:223-231                                    | 1      | Storm 闪电末端 0.88r 加半线宽后 16px 图标底部留边约 0.24px，低于「四周 ≥1px」纪律（四新图标唯一越线）——需验证可感性                                                                                                                                                                                                                                                                                                                                                                            | 闪电收尾至 ≤0.80r                                                                                                        | 新增                           | GUI 面板          |
| 18  | P3   | accel-app/src/pages/alarm.rs:114-120                                      | 1      | 红字提示为 ScrollArea 内条件行插入：首敲非法字符列表一次性下移 ≈18px、修回回跳（功能正确，非持续抖动）——需真机走查                                                                                                                                                                                                                                                                                                                                                                             | 若可感改恒占位（Visibility::Invisible）                                                                                  | 新增                           | GUI 面板          |
| 19  | P3   | accel-app/src/pages/weather.rs:211-225                                    | 1      | 距条 `(bar_w*hi).max(min+4.0)`：bar_w=0（钳 0 后）轨道不可见仍画 4px 孤立金点（极窄容器可达）                                                                                                                                                                                                                                                                                                                                                                                                  | bar_w≤0 跳过绘制                                                                                                         | 新增                           | GUI 面板          |
| 20  | P3   | accel-app/src/window.rs:996-1027                                          | 10     | 测试临时目录 accel_startup_{pid} 无清理（FIX008.15 RAII 化漏网；对照 logging.rs 样板）                                                                                                                                                                                                                                                                                                                                                                                                         | 补 remove 或 RAII guard                                                                                                  | 新增（FIX008 漏网）            | 测试              |

### 二、参考级观察项（已归拢，2026-12-04）

> A009 的 13 条已按“已处理 / 条件豁免 / 永久豁免”归拢：修复项见 `x.progress.md` FIX009 与 FIX014.24–.34，豁免项见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

- **A008 十九条 19/19 在位零回退**：三路 agent git show 补盲区仅发现清扫面漏网（文档/桩/测试目录），无一项行为回退；FIX008 新增 tick 并发逻辑专项逐行审无确定性缺陷。
- **配置对账全绿**：base.json 28 键零死键（window_min_* 消费闭环、shortcuts.theme 删除有负断言测试锚定）；ui.json 缺键即 panic 策略下无「缺键走兜底」隐患；夹具 sha256 6/6 + counts 10/10 实测相符。
- **m.milestone 0.6.1.1 五节数字断言逐条实证成立**（8 死键恰 8、520×420、四枚图标、185 测试三组交叉核算一致、截图六帧、反向验收文件在位）。
- **CI/AGENTS 命令集全部有效**：四关卡与 rs-ci.yml 同源逐字一致，版本单源链路（base.json→build.rs→注入→parity 单测）完好。
- **本轮无 P0/P1**：产品路径无新增 unwrap/expect，总线/退出序列/平台降级纪律完好；两条确定性缺陷（#1 编译面、#2 闹钟域）边界清晰、修复成本低。

---

## 附录 A010：全量代码审计报告（第 10 轮，Rust 侧第 6 轮，2026-10-24）

> 范围：`rs/` 双 crate 49 个源文件 + 4 份静态配置 + Cargo 清单×3 + CI + fixtures + 根文档九件；`.archived/`、`rs/target/`、`.temp/` 排除。
> 方式：只读审计。主会话亲做 FIX009 回归复核（grep 20/20 + git show 4a48890 双口径）并亲核唯一 P2 的完整触发链（interface 回推 → bus drain → WinRT toast 文案）；core 业务／app 呈现／工程与文档三路并行全文通读后主会话合并去重（A009/FIX009 清扫残余注释族、w.study 收口残余族各并一条）。本轮为 FIX009（V0.6.1.2）之后的体检轮，重点为 FIX009 新增代码与其注释同步盲区。
> 修复实证补录（2026-10-24，FIX010 执行期口径）：#1 的拒绝/IO 失败分流落地时，ApplyRate 越界与 SetWeatherCity 未知城市的同款错位（遗留同根因）一并收口。
> 状态：✅ 已修复（FIX010 完成，V0.6.1.3——11 条全落地，任务清单见 x.progress.md）

### 零、上轮修复复核清单（FIX009，提交 4a48890）

**20 条 P 级修复全部在位，零行为回退**（主会话 grep 20/20 + 三路 agent git show 补盲区；FIX009 新增代码专项——normalize 双路径防御等价性、clamped_restore_geometry 咬合、恒占位/距条跳绘/Storm 收边——三审无功能缺陷）：

| 上轮条目                                                                                                                                                                                                                                                                                                                        | 现状        | 证据                                                                                                                                                                                                                             |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 桩 Theme 删 / normalize_i64_days / README 三态组 + AGENTS 连带清单 / 文档漏网族 / ConfigSaved 回推 / 几何上限 + clamped_restore_geometry / tick 收尾 / format_date_text / 四转发删+双登记 / forecast token / bool 订正 / pub(crate) / pollster / tiny+chip_height / Ink.info / 昼夜登记 / Storm 0.80 / 恒占位 / 零宽跳过 / RAII | ✅ 全部在位 | platform/mod.rs 桩两变体；alarm.rs:165,348,381；README rg 零命中 + AGENTS:120；interface.rs 四分支 saved 回推；上限 1e4 + window.rs 纯函数+单测；base.json:39-40 → weather.rs 字段化；ui.json chip_height 单值；其余逐条 rg 在位 |
| ——（注释层漏网，非行为回退）                                                                                                                                                                                                                                                                                                    | ⚠️ 漏改面   | FIX009 #14/#15 只删字段/键本体、相邻注释未随 → 本轮 #2（theme.rs:72/chip.rs:96 等 6 处）；完成注记「rg chip_size 零命中」验证语句不实 → #5                                                                                       |

### 一、P0–P3 修复清单（P0/P1 无；共 10 条 = P2×1 + P3×9）

> 性质：遗留 = 历轮已列未修；新增 = 本轮新发现（含 FIX009 连带/残留）。

| #   | 级别 | 文件:行号                                                                                           | 类型  | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                | 建议                                                                                                                                                                                                                                           | 性质                                         | 影响面                  |
| --- | ---- | --------------------------------------------------------------------------------------------------- | ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- | ----------------------- |
| 1   | P2   | accel-core/src/interface.rs:493-524 ＋ accel-app/src/bus.rs:327-329,190 ＋ platform/notify.rs:19-21 | 13/11 | **闹钟拒绝路径触发「配置保存失败：设置未能写入磁盘」假 toast（FIX009 #5 跨层连带）**：core 四分支把「操作被拒」（同时间同标签重复/超上限/不存在 id）也回推 ConfigSaved(false)，app drain 对 ConfigSaved(false) 无差别弹 WinRT toast「设置未能写入磁盘」——拒绝场景磁盘从未被写，对用户陈述假事实。确定性复现：闹钟页相同「时间+标签」添加两次 → 第二次弹盘失败 toast。同根因遗留：ApplyRate 越界/SetWeatherCity 未知城市拒绝同款错位 | 拒绝与 IO 失败分流：core 拒绝路径不回推 ConfigSaved（仅落盘失败回推；拒绝事实已由 AlarmsChanged 现值承载）——四分支改 if ok { saved=save; send ConfigSaved(saved) }；ApplyRate/SetWeatherCity 同口径收口；同步调整 bus_alarm_rejection 测试断言 | 新增（FIX009 #5 连带；同根因拒绝错位为遗留） | 闹钟服务/托盘与音频/GUI |
| 2   | P3   | 多处（合并）                                                                                        | 6     | **A009/FIX009 清扫残余注释组（6 处）**：theme.rs:72-73（Ink 注释仍列「info=信息」）；chip.rs:96（测试注释仍写 layout.chip_size）；alarm.rs:444-447（max_alarms() 文档仍引已删 get_max_alarms 契约且生产零调用成孤儿访问器）；audio.rs:112（消费方写 interface，实为 app bus AlarmTriggered 副作用）；static_config.rs:108（「sha256 一致零改写」本轮配置变更后失效）；pages/mod.rs:53（「镜像自 bus.apply 侧」指向不存在通路）      | 逐处订正；max_alarms() 删或改「单测锚定探针」注释                                                                                                                                                                                              | 新增（FIX009 残留）                          | 文档（源码注释）        |
| 3   | P3   | w.study.md:16,53,56,17,22 ＋ AGENTS.md:120                                                          | 6     | **w.study 仅深色/结构收口残余（5 处）**：:16 仍列「三态主题」；:53 「Visuals 深浅两套」；:56 widgets 仍含 switch；:17 配置路径旧基准（rs/config）；:22 「天气 50 城市」实为 17 城。**连带清单自身盲区实证**：三处散布在 w.study 第 1/2 节而 AGENTS:120 只锁 3.7 节——清单条目放宽为「w.study 主题/控件/路径相关表述（1/2/3.7 节）」                                                                                                  | 五处订正 + AGENTS 清单条目放宽表述                                                                                                                                                                                                             | 新增（#3 同族漏网）+遗留（:17/:22）          | 文档                    |
| 4   | P3   | AGENTS.md:10 ＋ x.progress.md:46                                                                    | 6     | `ACCELWORLD_UI_SHOT=<目录> cargo run` POSIX env 前缀语法在 AGENTS 强制的 pwsh 会话不可执行（README $env: 形态正确）                                                                                                                                                                                                                                                                                                                 | 两处改 $env: 形态                                                                                                                                                                                                                              | 遗留                                         | 文档                    |
| 5   | P3   | x.progress.md:569 ＋ :5                                                                             | 6     | FIX009.14 完成注记「rg chip_size 零命中」与现树不符（验证语句失实）；:5 行尾「当前阶段为 A009」提交后未翻转                                                                                                                                                                                                                                                                                                                         | 注记订正 + 状态行翻转                                                                                                                                                                                                                          | 新增                                         | 文档                    |
| 6   | P3   | rs/crates/accel-core/Cargo.toml:15                                                                  | 12    | chrono-tz 列为正式依赖但 core 生产零使用（仅 cfg(test)）                                                                                                                                                                                                                                                                                                                                                                            | 移入 [dev-dependencies]                                                                                                                                                                                                                        | 遗留                                         | 配置体系                |
| 7   | P3   | accel-core/src/alarm.rs:483-497                                                                     | 2     | replace_alarm 不校验 time、不规范化 repeat_days（当前 ReplaceAlarm 零生产者不可达；接线即复刻 A009 #2 静默不响形态）                                                                                                                                                                                                                                                                                                                | 接线前补 parse_alarm_hhmm + normalize_i64_days                                                                                                                                                                                                 | 遗留                                         | 闹钟服务                |
| 8   | P3   | accel-core/src/settings.rs:160-165                                                                  | 10    | countdown_targets 装载对非对象/空名条目静默 continue 无日志（对照闹钟装载 warn 口径不一）                                                                                                                                                                                                                                                                                                                                           | 补 tracing::warn                                                                                                                                                                                                                               | 遗留                                         | 配置体系                |
| 9   | P3   | accel-app/src/widgets/slider.rs:87,128                                                              | 5     | draw() 的 rect 形参零使用 + 尾部 let _ 压警告（私有函数）                                                                                                                                                                                                                                                                                                                                                                           | 删形参与占位行                                                                                                                                                                                                                                 | 遗留                                         | GUI 面板                |
| 10  | P3   | .gitignore（两块）                                                                                  | 12    | .vscode/ 条目重复两条                                                                                                                                                                                                                                                                                                                                                                                                               | 删一条                                                                                                                                                                                                                                         | 遗留                                         | 配置体系                |

### 二、参考级观察项（已归拢，2026-12-04）

> A010 的 12 条已按“已处理 / 条件豁免 / 永久豁免”归拢：修复项见 `x.progress.md` FIX010/FIX013 与 FIX014.24–.34，豁免项见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

- **FIX009 二十条 20/20 在位零行为回退**：normalize 双路径防御等价性逐分支验证通过；clamped_restore_geometry 与 core parse 咬合验证通过；恒占位/距条跳绘/Storm 收边三审无功能缺陷。
- **token 对账双绿**：ui.json 35 键、base.json 30 键（含新增 weather_forecast_* 两键闭环）全消费零死键；夹具 sha256 6/6、counts 抽测全对。
- **m.milestone 0.6.1.2 六节断言逐条实证成立**（含 650×525 = 520×420×1.25 数学吻合、187 测试静态计数三处口径一致、反向验收文件在位）。
- **README 复扫零残留零新增失实**；AGENTS 热键两键/技术栈 glow 表述准确；4a48890 提交范围与正文逐条相符。
- **本轮无 P0/P1**；唯一 P2 是 FIX009 #5 的跨层语义连带（修复引出的新可见性问题）——印证「审计→修复→再审计」循环对跨层改动语义的把关价值。

---

## 附录 A011：全量代码审计报告（第 11 轮，Rust 侧第 7 轮，2026-10-28）

> 范围：`rs/` 双 crate 52 个源文件 + 4 份静态配置 + Cargo 清单×3 + CI + 根文档；`.archived/`、`rs/target/`、`.temp/` 排除。
> 方式：只读审计。主会话亲做 FIX010 回归复核（grep 10/10）+ 机检对账（token 双向/unwrap 盘点/说明区完整性）+ 亲读 interface/weather/bus/time_dilation/settings/toast/window 核心链；三路子代理并行全文通读（A core 基础 / B core 业务 / C app 全组）+ git show caac633 补盲区后主会话合并去重，关键条目亲验（slider 落盘路径/armed 行号/死键零消费复核）。
> 本轮为 FIX010（V0.6.1.3）后历经 UIR2/3/4 + PL016 大改的体检轮，重点为 A010 后约 1900 行新增/重写代码。
> 豁免：本轮无新增豁免定案（观察项 24 条经用户复核全部维持观察级）。
> 状态：✅ 已修复（FIX011 完成，V0.6.2.1——20 条全落地，任务清单见 x.progress.md）

### 零、上轮修复复核清单（FIX010，提交 caac633）

**十条修复 grep 10/10 在位，行为零回退**；git show 对比补盲区发现一处**修复范围漏列**（→ P2-1）：

| 上轮条目                                                    | 现状                     | 证据                                                                                   |
| ----------------------------------------------------------- | ------------------------ | -------------------------------------------------------------------------------------- |
| #1 拒绝/IO 分流（闹钟四命令+ApplyRate+SetWeatherCity 六处） | ✅ 在位                  | interface.rs:527-569 四分支 `if ok { save+push }` + 测试 ：1429/:1461 双口径           |
| #2 注释清扫六处                                             | ✅ 在位（一处漏网→P3-5） | theme/chip/alarm/audio/static_config/pages/mod 逐处订正；static_config.rs:2 模块头漏网 |
| #3 w.study 五处+AGENTS 清单放宽                             | ✅ 在位                  | rg「三态主题\|switch\|50 城市」零命中                                                  |
| #4 $env: 形态两处                                           | ✅ 在位                  | AGENTS.md:10 / x.progress.md:46                                                        |
| #5 注记订正+状态行翻转                                      | ✅ 在位                  | x.progress:5 已为「PL016 审核精修」                                                    |
| #6 chrono-tz 移 dev                                         | ✅ 在位                  | accel-core/Cargo.toml:20-23 dev 段+双注释                                              |
| #7 replace_alarm 防线                                       | ✅ 在位                  | alarm.rs:485-505 + 单测 :954-980                                                       |
| #8 countdown warn                                           | ✅ 在位                  | settings.rs:166/:174                                                                   |
| #9 slider rect 形参删                                       | ✅ 在位                  | slider.rs:130 四参全用                                                                 |
| #10 .gitignore 去重                                         | ✅ 在位                  | .vscode/ 单条 :15                                                                      |
| ——（文档一致性专项）                                        | ✅ 全绿                  | 徽章==base.json==0.6.2.0；PL016.01-.18 连续；A001-A010 递增                            |
| ——（A010 #1 范围漏列）                                      | ⚠️ 漏改面                | caac633 diff 仅触碰 6 分支；世界/倒计时/几何六命令拒绝路径未列未改 → P2-1              |

### 一、P0–P3 修复清单（P0/P1 无；共 19 条 = P2×3 + P3×16）

> 性质：遗留 = 历轮已列未修；新增 = 本轮新发现。

| #   | 级别 | 文件:行号                                                                                                                                | 类型  | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | 建议                                                                                                                                                             | 性质                           | 影响面                            |
| --- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------ | --------------------------------- |
| 1   | P2   | accel-core/src/interface.rs:571-594 ＋ accel-app/src/bus.rs:384-393                                                                      | 13/11 | **拒绝/IO 分流只收口六处漏六命令**：AddWorldCity（未知城 :245）/RemoveWorldCity（不存在 :265）/SetBaseTimezone（未知 tz :274）/SetWindowGeometry（非法串 :293）/AddCountdownTarget（空/同名 :311）/RemoveCountdownTarget（不存在 :335）拒绝路径仍无条件回推 ConfigSaved(false) → bus.rs:387 无差别弹「配置保存失败」toast + WinRT 驻留——磁盘从未被写。四命令被页面级前置校验挡住（单动作不可达）；Remove 两命令存在竞态窗：磁贴须等 ConfigSaved 回拉才消失，快速双删第二发命中「不存在」即确定性误弹。bus.rs:384「core 侧拒绝路径不再回推 false」注释随之失实 | 六分支照 :527-530 模式改 `if ok { save+push }`（success 侧保留回推——bus need_reload 依赖 :405）；bus.rs:384 注释随修；补总线级拒绝不回推回归测试（现仅闹钟域有） | 遗留（A010 #1 同根因漏改面）   | 配置体系/世界时钟/倒计时/托盘通知 |
| 2   | P2   | accel-app/src/widgets/toast.rs:38,64                                                                                                     | 3+1   | **堆叠垂直步距 80.0 硬编码 < 换行卡高**：`margin + i*80.0`；错误 reason 含 reqwest Display 原文（core FetchErr 直接内嵌 URL 长串）可达 3-4 行，卡高 >80px 时多条同屏确定性重叠遮挡                                                                                                                                                                                                                                                                                                                                                                            | 步距进 ui.json layout 域；中期改逐卡实测高度顺序堆叠                                                                                                             | 新增                           | GUI 面板                          |
| 3   | P2   | accel-app/src/pages/mod.rs:75 ＋ countdown.rs:48-52 ＋ world.rs:43-46 ＋ alarm.rs:48-51                                                  | 3+4   | **交互/布局参数未进 ui.json 族（同根因合并）**：①抽屉宽 `available_width()*0.46` 钳 [280,420] 三个魔法数（layout 域有 dock_height 同类归宿）；②armed_delete 4s 超时常量三页三处硬编码且解除 if 块三处复制粘贴                                                                                                                                                                                                                                                                                                                                                 | 参数进 ui.json（drawer_width_ratio/min/max + armed_timeout_ms）；解除逻辑收 UiState 单源方法                                                                     | 新增                           | GUI 面板/配置体系                 |
| 4   | P3   | accel-app/src/widgets/slider.rs:60-69,107-109                                                                                            | 1     | **纯点击选值永不 ApplyRate 落盘**：commit 只挂 drag_stopped 与键盘去抖；egui 0.37 中未过拖动阈值的 click 其 dragged 恒 None → drag_stopped 恒 false；点击分支只发 SetRate（实时生效），持久化悬置到退出 SaveNow 兜底（save_config_now 含 rate），崩溃/强杀丢偏好，与注释「松手→ApplyRate」语义不符                                                                                                                                                                                                                                                            | click 释放帧补 on_commit（egui 保证 clicked 与 drag_stopped 互斥无双发）                                                                                         | 新增                           | GUI 面板/配置体系                 |
| 5   | P3   | accel-core/src/weather.rs:575-577 说明区 ＋ chinese_calendar.rs:297-310 说明区 ＋ static_config.rs:2 ＋ accel-app/src/widgets/chip.rs:11 | 6     | **注释/说明区失实族（同根因合并 4 处）**：①weather 说明区未随 PL016.03 更新（缺 StaleServed 与磁盘缓存链路）；②chinese_calendar 说明区漏 PL014.07 节日派生函数群（违「说明区涵盖所有函数」房规）；③static_config 模块头仍写「与 Python 零改写一致」与 :108 自订正版矛盾；④chip.rs /// 写「内边距 24」实现为 +26.0                                                                                                                                                                                                                                             | 逐处订正                                                                                                                                                         | 新增（历轮说明区同步盲区复发） | 文档（源码注释）                  |
| 6   | P3   | accel-core/Cargo.toml:5,26 ＋ accel-app/Cargo.toml:4                                                                                     | 12    | crate `version = "0.6.0"` 滞后产品段（现 0.6.2.0），core 说明区自述「对齐 0.6.1」已失实；无消费者（显示版本经 build.rs 注入），纯声明面漂移                                                                                                                                                                                                                                                                                                                                                                                                                   | bump 0.6.2 + 订正注释，或注释改「随 minor 段人工推进」口径                                                                                                       | 新增                           | 配置体系                          |
| 7   | P3   | rs/config/static/ui.json（scale.time_lg、motion.drawer_ms；spacing.xxl 仅 theme.rs:317 测试锚定）                                        | 12    | **死键 2 枚**：time_lg 零消费零锚定；drawer_ms 被 drawer_bouncy_hz_x10/zeta_x100 取代后残留。xxl 有递增校验测试锚定建议留                                                                                                                                                                                                                                                                                                                                                                                                                                     | 删两死键（static_config 测试键表若有锚定同步）                                                                                                                   | 新增                           | 配置体系                          |
| 8   | P3   | accel-app/src/widgets/toast.rs:57-61                                                                                                     | 5     | Area Id 含 `born.elapsed().as_nanos()` 每帧变化（依赖 egui Memory GC 兜底，无功能缺陷的反模式）                                                                                                                                                                                                                                                                                                                                                                                                                                                               | id 改锚 born 时刻单条生命周期稳定                                                                                                                                | 新增                           | GUI 面板                          |
| 9   | P3   | accel-app/src/bus.rs:194-198 ＋ widgets/toast.rs:53-56                                                                                   | 5     | ToastKind::Info 零生产者（仅 Toast::error 构造器；Info 金边分支死路）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | 删变体或补 Toast::info 待接线                                                                                                                                    | 新增                           | GUI 面板                          |
| 10  | P3   | accel-app/src/pages/alarm.rs:197-199                                                                                                     | 3+13  | 开关滑块 animate_value_with_time(0.1s) 未接 reduce_motion——同级行内动效唯一遗漏（chip/icon_button hover 均直取终态）                                                                                                                                                                                                                                                                                                                                                                                                                                          | 照 chip.rs:48-57 模式补分支                                                                                                                                      | 新增                           | GUI 面板                          |
| 11  | P3   | accel-app/src/window.rs:839-919                                                                                                          | 4     | install_fonts MiSans 分支与通用分支 ~20 行数字族装载重复                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 提取 install_digit_family helper                                                                                                                                 | 新增                           | 主流程编排                        |
| 12  | P3   | accel-app/src/pages/mod.rs:100                                                                                                           | 11    | `color32_at("window_bg", 23)` 绕过 theme::window_bg() 封装且 fallback 灰度 23 与封装内 15 双源                                                                                                                                                                                                                                                                                                                                                                                                                                                                | 改调封装                                                                                                                                                         | 新增                           | GUI 面板                          |
| 13  | P3   | accel-core/src/interface.rs:273-281                                                                                                      | 13    | set_base_timezone 缺「同值 = true 幂等短路」（set_weather_city/add_world_city 均有）——重复点击已选基准城每击一次全量 load+save+三快照重拉                                                                                                                                                                                                                                                                                                                                                                                                                     | 补同值短路                                                                                                                                                       | 新增                           | 配置体系/世界时钟                 |
| 14  | P3   | accel-core/src/interface.rs:21,597-599 ＋ types.rs:118-124                                                                               | 4     | 主题字面量 "auto/light/dark" 三源平行（THEME_CHOICES/SetTheme 映射/serde rename）                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | ThemePref 加 as_str() 单源                                                                                                                                       | 新增                           | 配置体系                          |
| 15  | P3   | accel-app/src/widgets/icon_button.rs:96-103 ＋ widgets/icons.rs:489-518                                                                  | 10    | 测试卫生族：①hit_area 恒真断言（assert_eq!(pad, 8.0) 对字面量自证永不失败）；②图标冒烟表缺 Check/Wind（18 变体只测 16，PL016.09 后加未补）                                                                                                                                                                                                                                                                                                                                                                                                                    | 改消费侧几何断言；补两图标入冒烟数组                                                                                                                             | 新增                           | 测试                              |
| 16  | P3   | accel-app/src/pages/countdown.rs:346-376                                                                                                 | 2     | 日期解析失败/DST 不存在时刻点加号静默 no-op（err_msg 仅覆盖 validate 失败）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | 解析失败复用红字提示位                                                                                                                                           | 新增                           | GUI 面板                          |
| 17  | P3   | accel-core/src/chinese_calendar.rs:138,167 ＋ interface.rs:498                                                                           | 6     | 格式卫生族：①两函数内层重复 use LunarRefHelper（模块头已同名导入）；②interface.rs:498 闭括号缩进错位 4 空格（rustfmt 幂等容忍非关卡违规，人工判读易误挂层级）                                                                                                                                                                                                                                                                                                                                                                                                 | 删两处内层 use；对齐缩进                                                                                                                                         | 新增                           | 农历日历/天气服务                 |
| 18  | P3   | accel-core/src/weather.rs:144-158                                                                                                        | 13/6  | series_strings 对「元素非字符串」也报 SeriesMissing（对照 series_numbers 同场景分 BadType）——错型/缺失不分档仅影响日志文案；:144 注释语病                                                                                                                                                                                                                                                                                                                                                                                                                     | 元素错型改 BadType(key) 并订正注释                                                                                                                               | 新增                           | 天气服务                          |
| 19  | P3   | accel-app/src/window.rs:258-268（需验证）                                                                                                | 1/2   | 退出几何存档未钳域：Windows 最小化窗口 OS 矩形惯例 (-32000,-32000) 将被 parse_window_geometry :686 拒绝 → 走 #1 误弹链且几何未存档。eframe 最小化态 outer_rect 实际值需实测                                                                                                                                                                                                                                                                                                                                                                                   | 发送前钳制/最小化跳过存档                                                                                                                                        | 新增（需验证）                 | 窗口几何/托盘退出                 |

> 运维事项（不占 P 级）：holidays.json 数据上界 2026，2027 放假安排公布（惯例 2026-11）后需重跑导出脚本并同步 manifest——weather.rs/chinese_calendar 说明区已有姿态登记，届时触发。

### 二、参考级观察项（已归拢，2026-12-04）

> A011 的 24 条已按“已处理 / 条件豁免 / 永久豁免”归拢：修复项见 `x.progress.md` FIX011/FIX013 与 FIX014.24–.34，豁免项见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

- **A010 十条 10/10 在位零行为回退**，文档一致性专项全绿（徽章/编号/递增三口径）。
- **分层契约零违规**：三路独立核实 app 侧零直调 core 写方法、17 命令变体穷尽接线、8 事件变体全消费。
- **PL016 新链路双侧咬合实证**：StaleServed 先 Updated 后 Failed 契约与 bus「失败保留旧值」闭环对上；磁盘缓存城市名先经封闭集校验（路径注入面排除）；缓存 payload 字段演进走 `.ok()?` 静默无 panic 面。
- **夹具 sha256 人工重算 6/6 与 manifest 逐字节相符**；12 重叠城坐标两表全等；icon_for_code 28 码段无缺口。
- **DST/跨天闹钟行为正确**：去重键含日期维度，秋拨双过天然防重、春拨跳过分钟不响（与 Python 逐行对齐）；armed_delete 三页 key 带页面前缀无互踩。
- **提频窗口全部收口**，无常驻 16ms 忙转路径；Spring dt 钳首帧/长隐藏两边界推演通过。
- **本轮无 P0/P1**；唯一 P2 行为级（#1）是 A010 #1 修复的范围漏列而非新代码引入——印证「审计→修复→再审计」循环价值与「修复清单要按根因穷尽命令面」的教训。

---

## 附录 A012：全量代码审计报告（第 12 轮，Rust 侧第 8 轮，2026-10-28）

> 范围：`rs/` 双 crate 52 源文件 + 4 静态配置 + Cargo 清单×3 + 根文档；`.archived/`、`rs/target/`、`.temp/` 排除。
> 方式：只读。主会话亲做 A011 十九条修复回归复核（grep 19/19 + git show 7578106 抽查六分支/三页）+ 文档一致性专项；三路子代理并行全文通读（A core 基础 / B core 业务 / C app 全组，含 egui registry 源码实证）；主会话亲验唯一行为级回归后合并去重。
> 本轮为 FIX011（V0.6.2.1，30 文件 +491/−176）后体检轮。
> 豁免：本轮无新增豁免定案（新增观察项 14 条经处置全部维持观察级，A011 定案 24 条维持）。
> 状态：✅ 已修复（FIX012 完成，V0.6.2.2——12 条全落地，任务清单见 x.progress.md）

### 零、上轮修复复核清单（FIX011，提交 7578106）

**A011 十九条修复 19/19 在位，零回退**；git show 逐文件对比发现 **1 处修复引入回归**（→ P2-1）：

| 上轮条目                                  | 现状                                          | 证据                                                                                                                                          |
| ----------------------------------------- | --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| #1 六命令拒绝分流（前置校验+测试）        | ✅ 在位且等域成立                             | 六分支前置与方法内校验逐对验证等域；17 变体「拒绝不发 ConfigSaved」穷尽复核全局成立；测试 interface.rs:1535 双断言（拒绝不发 + success 仍发） |
| #2 toast 步距 token                       | ✅ 在位（数值残余→P3-9）                      | toast.rs:41 token 消费；步距 88 仍 <多行卡高                                                                                                  |
| #3 drawer_width/armed token+单源          | ✅ 在位（测试锚定缺→P3-10）                   | theme.rs:204-208 / bus.rs:88-94 / 三页 armed_delete_tick                                                                                      |
| #4 滑杆点击落盘                           | ✅ 在位无双发实证                             | egui registry 源码：click 闩锁/拖动阈值互斥，OR 单发                                                                                          |
| #5 注释失实族                             | ✅ 主体在位（新文本不全→P3-4；连带遗漏→P3-4） | rg 失实词清零                                                                                                                                 |
| #6/#7 Cargo 对齐/死键                     | ✅ 在位                                       | 双 Cargo 0.6.2；time_lg/drawer_ms 零残留                                                                                                      |
| #8-#12（Id/Info/reduce/helper/window_bg） | ✅ 在位                                       | toast.rs:61 born 锚 / weather.rs:77 info / alarm.rs:194 / window.rs:884,903 / pages/mod.rs:101                                                |
| #13/#14 幂等短路/主题单源                 | ✅ 在位（derive 面→P3-5）                     | interface.rs:277；as_str/parse 消费在案                                                                                                       |
| #15 测试卫生                              | ✅ 在位                                       | hit_side 可失败断言；冒烟 18 变体                                                                                                             |
| #16 解析反馈                              | ⚠️ 引入回归                                   | 漏「草稿非空」门 → P2-1（alarm.rs:143 有门对照）                                                                                              |
| #17/#18/#19 格式/分档/最小化              | ✅ 在位                                       | use 清零+缩进对齐；BadType 长度判定链核实闭合、夹具零影响；minimized 守卫 fail-safe 方向正确                                                  |
| ——（文档一致性）                          | ✅ 全绿                                       | 徽章==base.json==0.6.2.1；FIX011 全勾；A010/A011 递增                                                                                         |
| ——（专项确认）                            | ✅                                            | time_dilation.rs 零改动实证；base.json 23 键对账零漂移（shortcuts 经 hotkey.rs JSON pointer 消费）                                            |

### 一、P0–P3 修复清单（P0/P1 无；共 11 条 = P2×2 + P3×9）

> 性质：遗留 = 历轮已列未修；新增 = 本轮新发现。

| #   | 级别 | 文件:行号                                                                                       | 类型 | 描述                                                                                                                                                                                                                                                                                      | 建议                                                                                                                    | 性质                       | 影响面            |
| --- | ---- | ----------------------------------------------------------------------------------------------- | ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | -------------------------- | ----------------- |
| 1   | P2   | accel-app/src/pages/countdown.rs:342-364（显示 :382-384）                                       | 1/3  | **FIX011.16 引入：空草稿红字常驻**。parse_target_text("") 返 None → err_msg 恒为「时刻无法解析…」——页面初开、添加成功清空草稿后、仅填名称未填时刻时红字永久显示；对照 alarm.rs:143 同款提示有 `!is_empty() && !valid_hhmm` 门，倒计时侧漏门；空名「名称不能为空」同为无门常驻（存量同族） | err_msg 计算加 `!state.countdown_draft_at.is_empty()` 前置（名称红字加 `!name.is_empty()` 门）；长文案布局随 P3-11 处理 | 新增（FIX011.16 回归）     | GUI 面板          |
| 2   | P2   | accel-core/src/weather.rs:330                                                                   | 3    | **磁盘缓存 30 天上限硬编码**：DISK_CACHE_MAX_AGE_SECS 游离 token 体系——同域已有 6 枚 weather_* token（FIX007.9 纪律），本常量独例外；A011 精读漏报本轮补列                                                                                                                                | 增 weather_disk_cache_max_age_s token（2592000）经 Static 读取                                                          | 新增（A011 漏报补列）      | 天气服务/配置体系 |
| 3   | P3   | accel-core/src/alarm.rs:1011（测试 :1001-1016）                                                 | 10   | **测试时间炸弹**：夹具 created_at "2027-01-01T06:00:00"+time 07:00，from_value_list 内部取 Local::now()——2027-01-01 07:00 后过期禁用生效，assert!(enabled) 确定性转红                                                                                                                     | created_at 改远期固定值（"9999-12-31T00:00:00"）零产品代码改动                                                          | 新增                       | 测试              |
| 4   | P3   | widgets/toast.rs:109 ＋ widgets/slider.rs:40,178 ＋ window.rs:2,1106 ＋ chinese_calendar.rs:302 | 6    | **说明区/注释失实族（同根因 4 处合并）**：①toast 关联配置漏 layout.toast_step；②slider「松手→on_commit」缺点击路（FIX011.04 半句）；③window.rs 模块头/说明区仍写「侧栏」（UIR4 已废）；④chinese_calendar「扫春节/除夕锚点」漏法定表与 6 项传统规则（FIX011.05 新文本自身不全）            | 逐处订正                                                                                                                | ①②④新增 ③遗留（UIR4 残留） | 文档（源码注释）  |
| 5   | P3   | accel-core/src/types.rs:118-124 ＋ alarm.rs:119,140-148                                         | 5    | **serde derive 死代码族（同根因 2 处合并）**：ThemePref 的 Serialize/Deserialize 全 workspace 零消费（「serde rename 锚定」注释实为不可达承诺——漂移无测试可红）；Alarm::Deserialize 与 AlarmDraft 双 derive 零 serde 消费                                                                 | ThemePref 补锚定单测（to_value(Dark)=="dark" 双向）使承诺可失败；alarm 侧删三死 derive 或注释登记预留                   | 新增（需验证）             | 配置体系/测试     |
| 6   | P3   | accel-core/src/interface.rs:377-384（配合 alarm.rs:508-514）                                    | 2    | 一次性闹钟「命中检查」与「自动禁用」分两次加锁——多线程 runtime 下用户手动 ToggleAlarm 可插队，盲翻把刚关停的闹钟翻回启用并随落盘固化（亚毫秒窗理论可达）                                                                                                                                  | 调度侧改幂等 set_enabled(id, false) 或合并单次锁内                                                                      | 新增（需验证）             | 闹钟服务          |
| 7   | P3   | accel-core/src/interface.rs:584,611-615,625-628                                                 | 9    | FIX011.01 三前置校验（RemoveWorldCity/AddCountdownTarget/RemoveCountdownTarget）各引入一次全量 settings::load，方法内再 load——单命令双次装载                                                                                                                                              | 中期：六方法返回三态枚举收拢单次装载；短期可接受                                                                        | 新增                       | 配置体系          |
| 8   | P3   | accel-core/src/chinese_calendar.rs:108-114                                                      | 10   | holidays.json 上界 2026，装载期无「当前年份超数据范围」提醒——2027 法定节假日静默缺失日志零线索（A011 运维事项的触发信号缺口）                                                                                                                                                             | get_or_init 闭包内超界 tracing::warn! 一次                                                                              | 新增                       | 农历日历/运维     |
| 9   | P3   | accel-app/src/widgets/toast.rs:41                                                               | 9/3  | 步距 88 仍低于多行卡高（error reason 含 URL 3-4 行卡高 ≈100px+）——A011 #2 核心重叠面未随修复消除                                                                                                                                                                                          | 短期 toast_step 提 ≥120 或限 body 行数；中期逐卡实测高度堆叠                                                            | 遗留（A011 #2 残余）       | GUI 面板          |
| 10  | P3   | accel-app/src/theme.rs:204-210                                                                  | 10   | drawer_width 注释自述「纯函数可测」但零测试锚定（比例/钳界/min>max 损坏配置 panic 面无回归锚）                                                                                                                                                                                            | 补锚定测试                                                                                                              | 新增（FIX011.03 连带）     | 测试              |
| 11  | P3   | accel-app/src/pages/countdown.rs:382-384（随 P2-1 修复）                                        | 6    | err_msg 长文案（30+ 字）在 horizontal 行内窄抽屉横向溢出裁切                                                                                                                                                                                                                              | 移出行外独立行或截断，随 P2-1 一并                                                                                      | 新增（P2-1 连带）          | GUI 面板          |

> 运维事项延续：holidays.json 2027 安排已于 2026-11-22 补入（国办发明电〔2026〕10 号）；下一次 2028 安排公布后重跑导出脚本（装载期 warn 为其触发信号）。

### 二、参考级观察项（已归拢，2026-12-04）

> A012 的 14 条已按“已处理 / 条件豁免 / 永久豁免”归拢：修复项见 `x.progress.md` FIX012 与 FIX014.24–.34，豁免项见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

- **A011 十九条 19/19 零回退**，文档一致性全绿；time_dilation.rs 零改动实证。
- **FIX011.01 修复质量三重验证**：六分支与方法内部校验等域逐一成立、17 变体拒绝语义穷尽复核全局成立、success 侧回推保留双断言。
- **slider 落盘修复经 egui registry 源码实证**：click 闩锁与拖动阈值互斥、OR 单发——修复正确性靠源码不靠推断。
- **install_fonts 重构等价性逐分支对齐**；minimized 守卫 fail-safe 方向正确（None 仍存档，拒绝侧静默兜底闭环）。
- **A011 修复引入 1 处回归被本轮即抓**（P2-1）——「审计→修复→再审计」循环对修复自身的把关价值再度实证。
- base.json 23 键对账零漂移（shortcuts 经 JSON pointer 消费——对账方法论修正）。

---

## 临时记录：后续候选事项（2026-09-12 随手记，未立项、未排期）

> 性质：临时清单，只记方向不拆任务；正式立项时移入对应 PL 预记并细化到 x.progress.md

1. **UI 减法清理**：通盘排查并删减无用的 UI 项目；倒计时的目标输入改为更现代的日期时间选择方式
2. **世界时钟增强**：新增显示功能（形态待定）；同步调研时区与主要城市的对照表或可用 API，评估替代/补充现有城市表的可行性
3. **天气强化**：天气 API 能力增强（含既有顺延项"小时级预报"）与天气卡 UI 显示同步升级
4. **闹钟现代化**：闹钟页面视觉与交互更现代、优雅，支持多个闹钟的设定与管理
5. **后端清理**：排查无调用的后端程序与模块，确认后删除

---

## Rust 重构总纲：AccelWorld RS（2026-10-16 立项，接替 Python 版）

> 决策（用户 2026-10-16 拍板）：①计划与五 PL 切分认可；②Python 内容与 UI 全部移入新建 `.archived/`（git 忽略），Rust 项目按标准结构新建于仓库根；③**版本策略：同一产品延续身份，换引擎不换版本号段——重构定版仍为 0.6.0.0 段**（版本单一来源 base.json，开发期按 patch 位递增如 0.6.0.3，PL015 定版发布）；④HTML 原型暂不定稿，以当前页面效果 + AI 决策的合宜呈现为 v1 基准，UI 雕刻为重构完成后独立阶段（不占五 PL 容量）。
> 技术栈（定案）：GUI = egui + eframe(wgpu) + egui_extras，玻璃 = PaintCallback 跑 WGSL（GLSL 资产移植）+ windows-rs DWM Acrylic；集成 = tray-icon/muda + global-hotkey + winrt-notification + rodio；后端 = tokio + reqwest(rustls) + chrono/chrono-tz + lunar-rust + serde/serde_json + tracing/tracing-appender。
> 架构：cargo workspace——`crates/core`（纯业务零 GUI，Python modules/config/data/utils 的等价物）+ `app`（egui 前端）；core 每帧被拉取渲染，tokio 后台线程管网络与闹钟调度经 channel 喂主循环；`config/static/*.json` token 体系原样平移。
> parity 度量衡：Python 版（0.6.0.0）冻结为 golden 基准——PL011 导出行为夹具（fixtures JSON），Rust 侧全程对夹具断言；农历 parity 为最高风险项（PL012 集中对决，兜底个别字段本地实现）。
> 旧版处置：夹具导出并复验可从归档再生后，Python 全量移入 `.archived/`（.gitignore 增补 `.archived/`）；归档保持可运行（夹具再生/对照查询用）。
> 排期（五 PL 直线依赖）：

- PL011 工程地基 + 核心域一期（workspace/夹具导出/config/time_dilation/weather/CI/归档）
- PL012 核心域二期（农历 parity/节假日数据化/alarm/数据表/rodio → core 全量 parity）
- PL013 egui 外壳与玻璃地基（窗口 Acrylic/字体/WGSL 玻璃/theme/胶囊导航/设置浮窗/日志）
- PL014 五页功能落地 + 设置浮窗（以 HTML 原型 v1 为基准：时钟/倒计时多目标/世界时钟城市管理/天气增强/闹钟快捷）
- PL015 系统集成与收口（托盘菜单树/热键/系统通知/版本单源 build.rs/文档迁移）

> 出口标准：PL015 = 四关卡全绿 + 自动化验收通过（不做人工测试与定版仪式）；UI 雕刻另立项。

### 总纲修订一：结构镜像与信号接口（2026-10-16 用户确认，随任务细化同步）

> **结构镜像原则**：Rust 工程以 Python 现结构为母版一比一镜像，PL011.02 建骨架时目录全量落位（含空模块占位），**禁止大文件后拆**。注释房规的 Rust 对等物：`///` 中文文档注释（1-3 行，对应函数注释规则）+ 模块头 `//!` 说明 + 文件尾 `// ===== 说明区` 保留。测试布局：core 各模块内联 `#[cfg(test)]` 就近单测 + `rs/tests/` 放夹具驱动集成测试。

> **镜像映射表**（Python → Rust，PL011.02 验收对照物）：
>
> | Python                                  | Rust                                                                    |
> | --------------------------------------- | ----------------------------------------------------------------------- |
> | main.py（装配/CLI）                     | app/src/main.rs                                                         |
> | ui/main_window.py（主窗装配器）         | app/src/window.rs                                                       |
> | interface/（AppInterface 七域 + types） | core/src/interface.rs + types.rs                                        |
> | modules/time_dilation.py 等             | core/src/time_dilation.rs / chinese_calendar.rs / weather.rs / alarm.rs |
> | config/settings.py                      | core/src/settings.rs                                                    |
> | config/static/（token 单例）            | core/src/static_config.rs（OnceLock）                                   |
> | data/（三数据表）                       | core/src/data/（include_str JSON + 强类型）                             |
> | utils/（logger/retry/file_utils）       | core/src/util/                                                          |
> | ui/panels/（七面板纯展示）              | app/src/pages/（clock/countdown/world/weather/alarm.rs）                |
> | ui/tools/（展示运算纯函数）             | app/src/tools/                                                          |
> | ui/gl/（画布/场景/着色器）              | app/src/glass/（shader.rs/surface.rs/painter.rs）                       |
> | glass_nav + 自绘控件                    | app/src/nav.rs + app/src/widgets/（slider/ring/chip/glass_card.rs）     |
> | backdrop.py + system_tray.py            | app/src/platform/（acrylic/tray/notify/hotkey.rs）                      |

> **前后端解耦（信号接口）**：core 不知 egui、app 不直碰业务，两端仅经 interface 的命令/事件总线通信——
>
> - `FrontendCommand`（枚举）：UI 意图（SetRate/AddAlarm/RemoveAlarm/AddCountdownTarget/SetCity/...）
> - `BackendEvent`（枚举）：后端事实（Tick(TimeInfo)/WeatherUpdated(WeatherData)/AlarmTriggered(Alarm)/...）
> - 物理通道：tokio mpsc 双向；`app/src/bus.rs` 每帧 drain 事件、按需发命令；core::interface 同时提供纯同步查询方法（拉）与事件流（推）——Python「UI 定时器拉取」习惯的 Rust 对等物
> - 硬保障：CI 校验 core 依赖树零 egui/eframe（单向分层从约定升级为机器强制）
> - 契约边界（A005 #12 明确，2026-10-18）：app 侧**写操作**一律经命令总线；**只读**的渲染 token（`static_config::Static`）、DTO/纯常量（`types`/`PresetSound`/`CountdownTarget`）、数据检索（`data::cities`/`world_cities`）与平台播放封装（`audio`）允许直取——原「唯一入口」表述把只读读取也纳入，属过度约束（每帧渲染取 token 经总线转一层无价值）

> **粒度原则**：一个任务 = 一个可独立验证的交付物（PL011-015 共 59 条）；执行偏移以「镜像映射表 + interface 七域契约」为锚回正。

### 总纲修订二：PL011–PL015 详细技术方案（2026-10-16 补齐「怎么做」）

> 本节是 59 条任务的实现依据：结构定义 / 接口签名 / 数据 schema / 状态模型 / 验证流程全部落死。执行中与 x.progress 条目冲突时以本节为准回正。

#### PL011 详细方案：工程地基 + 核心域一期

**A. 工程树（PL011.02 验收对照物，精确到文件）**

```
rs/
├── Cargo.toml                    # [workspace] members = ["crates/*"]，workspace.dependencies 统一版本
├── rust-toolchain.toml           # channel = "stable"
├── rustfmt.toml / clippy.toml
├── fixtures/                     # golden 夹具（git 入库）
│   ├── time_vectors.json / config_behavior.json / weather_samples.json / lunar_samples.json
├── tests/                        # 夹具驱动集成测试（parity.rs 等）
└── crates/
    ├── accel-core/               # 纯业务，零 egui（CI 强制）
    │   ├── Cargo.toml
    │   └── src/{lib.rs, types.rs, interface.rs, time_dilation.rs, chinese_calendar.rs,
    │            weather.rs, alarm.rs, settings.rs, static_config.rs,
    │            data/{mod.rs,cities.rs,timezones.rs,weather_codes.rs},
    │            util/{mod.rs,retry.rs,file_io.rs}}
    └── accel-app/                # egui 前端
        └── src/{main.rs, window.rs, bus.rs, theme.rs, nav.rs,
                 glass/{mod.rs,shader.rs,surface.rs,painter.rs},
                 pages/{mod.rs,clock.rs,countdown.rs,world.rs,weather.rs,alarm.rs},
                 widgets/{mod.rs,glass_card.rs,slider.rs,ring.rs,chip.rs},
                 tools/{mod.rs,clock.rs,countdown.rs,alarm_text.rs},
                 platform/{mod.rs,acrylic.rs,tray.rs,notify.rs,hotkey.rs}}
```

**B. 依赖清单（workspace.dependencies，版本锁最新稳定）**
core：serde(derive) / serde_json / tokio(rt-multi-thread,macros,time,sync) / reqwest(rustls-tls,json) / chrono(clock) / thiserror / tracing；单测：httpmock。
app：eframe(wgpu) / egui / egui_extras / pollster / image / windows(Win32_Graphics_Dwm,Win32_UI_WindowsAndMessaging) / tray-icon / global-hotkey / rodio / chrono-tz；dev：httpmock 经 core 转接。
（lunar-rust / chrono-tz / rodio / tray 系在 PL012/PL015 各自任务引入，PL011 只装 core 所需 + app 占位）

**C. 通信协议 v1（types.rs + interface.rs，全部变体一次定义）**

```rust
// UI → 后端（意图）
pub enum FrontendCommand {
    SetRate(f64), ApplyRate(f64),                    // 实时生效 / 内聚落盘（对齐 set_rate/apply_rate 双档）
    RefreshWeather { city: String, force: bool }, AddWeatherCity(String), RemoveWeatherCity(String),
    AddAlarm(AlarmDraft), RemoveAlarm(String), ReplaceAlarm(Alarm), ToggleAlarm(String),
    AddCountdownTarget { name: String, at: chrono::DateTime<Local> }, RemoveCountdownTarget(String),
    AddWorldCity(String), RemoveWorldCity(String), SetBaseTimezone(String),
    SetTheme(ThemePref), SaveNow, Quit,
}
// 后端 → UI（事实）
pub enum BackendEvent {
    Tick(TimeInfo),                                  // 按倍率节奏推送
    WeatherUpdated { city: String, data: WeatherData },
    WeatherFailed { city: String, reason: String },
    AlarmTriggered(Alarm),
    AlarmsChanged(Vec<Alarm>),                       // 列表变更后回推全量（UI 无状态重建）
    ConfigSaved(bool), RateChanged(f64),
}
```

**D. interface.rs 结构与所有权模型**

```rust
pub struct AppInterface {          // app 持有，内部全 Arc，可跨线程移入 tokio 任务
    world: Arc<Mutex<TimeDilation>>,
    weather: Arc<WeatherClient>,   // WeatherClient 内部缓存 Mutex<HashMap<..>>
    alarms: Arc<Mutex<AlarmManager>>,
    settings: Arc<Mutex<Settings>>,// settings.rs 装载/落盘/容错门面
}
impl AppInterface {
    pub fn sync_query 七域方法（get_time_info/get_rate/get_alarms/... 对齐 Python AppInterface 一一对应）;
    pub fn spawn(self: Arc<Self>) -> (Sender<FrontendCommand>, Receiver<BackendEvent>);
    // spawn 内部：tokio task 主循环 select! { cmd = rx.recv() => 分发, _ = tick 定时器 => 发 Tick, ... }
}
```

规则：**同步查询只读快照（锁内 clone 出 DTO）；一切写操作走命令**——UI 不直接拿锁，杜绝锁跨帧。

**E. 夹具 schema（PL011.04 导出物格式）**

- time_vectors.json：`[{ "rate": 1.1, "std": "2026-09-13T09:00:00+08:00", "expect": { "accel": "022:26:24", "day_hours": 26, "tick_ms": 909, "remaining_h": .. } }]`（rate 边界/脏值/越界各含）
- config_behavior.json：`{ "roundtrip": {in, out}, "corrupt_backup": {in_file, bak_exists, default_restored}, "dirty_fields": [{field, bad_value, expect_default}] }`
- weather_samples.json：`[{ "name": "null_temp", "raw": {...}, "expect": "Err(NullField:temperature_2m)" } | { "raw": {...}, "expect": WeatherData }]`
- lunar_samples.json：`[{ "date": "2026-09-23", "expect": { "lunar_year": "丙午年", "shengxiao": "马", "lunar_month": "八月", "lunar_day": "廿三", "shichen": "午时", "jieqi": "秋分", "yue_phase": "蛾眉残月", "cai_shen": "正北", "position": "坎位", "info_str": "丙午年（马年）八月初三午时 月相：… 财神：…" } }]`（全年 366 天逐日 + 节气日加密抽样）
  导出脚本：Python 侧 `.archived` 可再生，输出前 sha256 自登记；Rust 侧 serde 反序列化为强类型夹具结构。

**F. 各模块设计要点**

- static_config.rs：`pub struct Static { pub base: serde_json::Value, pub ui: serde_json::Value }` + `Static::get() -> &'static Static`（OnceLock，启动 main 装配期 init，未 init 使用 panic 带指引文案 = Python RuntimeError 等价）；访问器按域取键（`base_f64("rate_min")` 等），**键名常量集中在 impl 内**对应 Python 零硬编码读取层
- settings.rs：`UserConfig` serde 字段名与 Python 完全一致（time_dilation_rate/theme/last_city/last_timezone/countdown_target/alarms/world_pins/window_geometry），`#[serde(default)]` + 默认值**从 Static 单源取**（Default 实现读 base.json，对齐 default_factory 行为）；load：损坏 → 转存 .bak（util::file_io）→ 默认值；save：原子写 + 白名单
- time_dilation.rs：`pub struct TimeDilation { rate: f64, day_start: DateTime<Local>, day_hours: i64 /* int(24*rate) 整数口径 */ }`；`fn time_info(&self, now) -> TimeInfo`（accel 推进公式与 Python 逐行对齐：day_start 固定当日 00:00 本地，accel = std 起点差 × rate，回绕取 day_hours）；tick_ms = 1000/rate 钳 [16,∞]；测试注入 now 参数（无 Clock 依赖，PL011 层面时间全参数化）
- weather.rs 解析层：`fn parse_open_meteo(v: serde_json::Value) -> Result<WeatherData, WeatherErr>`，WeatherErr 枚举（NullField(name)/BadType(name)/MissingField(name)/BadCode(u8)）逐分支对齐 Python 拒绝路径
- weather.rs 传输层：`WeatherClient { base: Url, cache: Mutex<HashMap<String,(Instant,WeatherData)>>, ttl: Duration, client: reqwest::Client }`；`async fn fetch(&self, city, force)`：白名单校验（scheme==https && host==open-meteo 常量）→ force 则清该城键 → GET → 解析 → 重试经 util::retry（RetrySpec{max:3, backoff:1s, 白名单错误}）→ 写缓存；**URL 由常量 + 已校验城市坐标拼接**（对齐 Python SSRF 防线）
- util::retry：`pub async fn retry<F, Fut, T, E>(spec: RetrySpec, f: F) -> Result<T, E> where E: IsRetryable`（IsRetryable trait 对齐 Python 白名单异常判定）

**G. PL011 验证流程（命令级）**

1. `cargo build --workspace` 绿；2. 结构对照 A 节树逐项；3. 故意在 core 引 egui → CI 依赖检查红，撤销绿；4. Python 夹具导出两次 sha256 一致；5. `cargo test -p accel-core` 输出含四类夹具断言计数（time/config/weather 各 N 条全绿）；6. httpmock 桩跑传输层五路径（命中/过期/重试耗尽/force/白名单拒）；7. 归档后再导出夹具哈希一致。

**H. PL011 完成记录（2026-10-16，全 14 条收口）**

G 节七项验证全过：build 绿/树对照零差异/egui 违例红（exit 1）撤销绿（exit 0）/夹具三跑 sha256 一致/63 测试全绿（含 time 47 向量·config 22 脏值·weather 61 样本·data 三表夹具断言）/httpmock 五路径绿/归档再生哈希一致。夹具清单：time_vectors 47、config_behavior 22 脏值 + 往返/损坏/未知键、weather_samples 61（35 收 26 拒）、lunar_samples 365 天 + 24 时辰、data_tables（17 城/8 时区/28 码 + 兜底）；manifest 自登记 sha256。

**执行偏移登记（plan 文本 vs 实做，以 Python 行为/结构事实为准回正）**：

1. 集成测试位置：rs/tests/ → crates/accel-core/tests/parity.rs（虚拟 manifest 根级目录不参与编译，占位测试从未运行即暴露）
2. CI 脚本：scripts/ci.sh → rs/ci.ps1（pwsh 对齐仓房规）；房规样例入 rs/README.md（不新建 CONTRIBUTING.md）；GitHub Actions 为 .github/workflows/rs-ci.yml（windows-latest）
3. serde_json **float_roundtrip 特性强制启用**：默认浮点解析可差 1 ULP（110.00000000000001 解析为 110.0），夹具位级 parity 的硬前提——已写入 rs/Cargo.toml 注释
4. tick 口径：plan 文本 clamp(16,∞) 有误，Python 实现为 max(1, min(clock_tick_ms, int(1000/rate)))，以 Python 为准
5. retry 规格：固定 delay 无 factor 指数退避（对齐 Python retry_call 实现而非 plan 文本）
6. weather_code 归一 i64：Python 动态类型渗漏（"0"/True 原样入 DTO），Rust 以 scalar_code_key 复刻查表语义（bool→1、整值浮点→整键、其余→未知），展示字段（weather/description/icon）位级 parity；BadCode 变体取消（未知码 Python 本就接受并回退）
7. SSRF 防线结构化：Python 运行期 scheme/host 白名单 + DNS 私网阻断 → Rust 构造期固定 base（生产 https 常量）+ URL 全派生 + 禁重定向；「host 篡改」在 Rust 下不可达，对应测试改为输入侧拒绝 + URL 派生断言
8. force 语义：Python 清全缓存 → per-city 清键（本总纲修订二·C 定案，多城市语义正确）
9. 配置白名单根：Python「项目根（**file** 相对）」→ exe 目录 + ACCELWORLD_WRITE_ROOT env + temp（编译型语言无源码根概念）
10. 序列化字节级偏移（值级等价）：serde_json 缩进 2 vs Python indent=4；JSON 文本 NaN/Infinity——Python 容忍并按脏值过滤（不转存），serde_json 判损坏走转存，两路径终点同为默认值
11. static_config：get_or_init 自初始化取代显式 init + 未 init panic（语义超集）；config.json 映射表不迁移（include_str 路径即唯一结构约定）
12. 夹具导出参数按覆盖等效微调：rate 集 {1.0,1.1,2.0,5.0,10.0,15.5,20.0} + 越界 {0.9,0.0,−3.0,20.1,100.0}、std 六时刻（含 23:59:59.999999/微秒三种尾数）、2026 全年实为 365 天
13. Python 归档执行：AI 不执行 git 写操作，用文件系统 mv（main.py 副本与 git 历史逐字节核验一致）；git 呈删除态，提交由用户定夺；AGENTS.md 仍为 Python 时代内容，验证命令自 PL011.14 起以 rs/ci.ps1 为准，重写归 PL015.04
14. 依赖版本落定（2026-10-16 crates.io）：serde 1.0.229/serde_json 1.0.154(+float_roundtrip)/tokio 1.53.3/reqwest 0.13.5（特性 rustls 已更名，非 rustls-tls）/chrono 0.4.45/thiserror 2.0.21/tracing 0.1.44/httpmock 0.8.3（Mock 无生命周期句柄，calls() 取代 hits()）

#### PL012 详细方案：核心域二期 → core 全量 parity

**A. LunarInfo DTO（chinese_calendar.rs，字段对齐 Python dataclass）**
`pub struct LunarInfo { lunar_year: String, shengxiao: String, lunar_month: String, lunar_day: String, shichen: String, jieqi: String, yue_phase: String, cai_shen_dir: String, position: String, public_holiday: String }` + `pub fn lunar_info_str(&self) -> String`（拼装顺序与标记契约逐字符对齐：`{年}（{生肖}年）{月}{日}{时辰} 月相：{X} 财神：{Y}方向（{Z}）`，节气/节日不入串——FIX003.5 定案延续）
**B. 实现路径三分法（PL012.01 出入清单的判据）**：lunar-rust 字段可用→直调用；API 有数据无便捷方法→本地薄实现（如月相名：lunar-rust 取农历日数 → 本地 30 日名称表映射，表从 lunar-python 源码导出为常量）；缺失→纯本地（财神方位：12 月支 → 方位表，表从 Python Cai_SHEN_DIRECTION 数据导出）。每条出入在 z.plan 登记来源。

**B'. PL012.01 字段级出入清单（2026-10-16 实测，107 代表日 × 7 字段 = 749 条比对，探针 examples/lunar_compare.rs）**：

| LunarInfo 字段           | 归属         | 依据（API 名 / 数据表来源）                                                                                                                                                                                                                                                                                           |
| ------------------------ | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| lunar_year（干支年）     | **直调**     | `Lunar::get_year_in_gan_zhi()` + "年"（107/107 全等）                                                                                                                                                                                                                                                                 |
| shengxiao（生肖）        | **直调**     | `Lunar::get_year_sheng_xiao()`（全等）                                                                                                                                                                                                                                                                                |
| lunar_month（农历月）    | **直调**     | `Lunar::get_month_in_chinese()` + "月"（全等，闰月"闰"前缀形态一致）                                                                                                                                                                                                                                                  |
| lunar_day（农历日）      | **直调**     | `Lunar::get_day_in_chinese()`（全等）                                                                                                                                                                                                                                                                                 |
| yue_phase（月相）        | **直调**     | `Lunar::get_yue_xiang()` + "月"（全等）——**消解 B 节预判**（无需本地 30 日名称表，lunar-rust 自带）                                                                                                                                                                                                                   |
| jieqi（节气）            | **直调**     | `Lunar::get_jie_qi()`（非节气日空串语义一致，含边界 ±1）                                                                                                                                                                                                                                                              |
| shichen（时辰）          | **纯本地**   | SHI_CHEN 12 档双时刻表移植（Python 同表，24 小时辰探针夹具已备）                                                                                                                                                                                                                                                      |
| cai_shen_dir/position    | **纯本地**   | 12 公历月 → 方位表（Python Cai_SHEN_DIRECTION 导出常量）                                                                                                                                                                                                                                                              |
| public_holiday（节日）   | **三级兜底** | T1 直调 `Lunar::get_festivals().first()`（春节/除夕/端午/中秋等农历节日日全等）；T2 holidays.json（chinese-calendar 全量导出——假日跨度多日 + 英文名经 HOLIDAY_TRANSLATION 中文化，运行时不再需要翻译表）；T3 CUSTOM_HOLIDAYS 12 西式/公历节日表移植。实测 38 DIFF 全部为 T2 跨度日与 T3 节日（T1 空），三级合流后闭合 |
| chinese_date（中文日期） | **纯本地**   | 星期中文表 + `format("%Y年%m月%d日")`                                                                                                                                                                                                                                                                                 |

零未决字段。lunar-rust 经 SolarRefHelper/LunarRefHelper trait 调用（`solar::from_ymd(y,m,d).get_lunar()`）。
**C. holidays.json schema**：`{ "2026": { "01-01": "元旦", "2026-01-28": "除夕", ... } }`（chinese-calendar 全量导出 + HOLIDAY_TRANSLATION 中文名），加载器 `fn holidays(year) -> Option<&Map>`（None = 超范围优雅降级空表，对齐 NotImplementedError 捕获路径）
**D. Alarm serde 结构（字段名/默认值与 Python to_dict 完全一致——持久化兼容硬约束）**

```rust
#[derive(Serialize, Deserialize)]
pub struct Alarm {
    pub label: String, pub time: String,                    // "HH:MM"
    #[serde(default = "default_preset")] pub sound_type: String,   // "preset"|"custom"
    #[serde(default = "default_classic")] pub sound_value: String,
    #[serde(default)] pub repeat_days: Vec<i64>,             // 0-6，空 = 一次性
    #[serde(default = "true_")] pub enabled: bool,
    #[serde(default = "gen_id")] pub id: String,
    #[serde(default = "now_iso")] pub created_at: String,
}
```

规范化在 `Alarm::normalize()`（构造后必调）：repeat_days 字符串强转 i64 / bool 剔除 / 越界剔除 / 去重；时间 HH:MM 校验失败 → Err。
**E. AlarmManager 状态机（触发判定，顺序即实现顺序）**
`fn should_trigger(&self, a: &Alarm, now: DateTime<Local>, ) -> bool`：enabled? → HH:MM 等值? → repeat_days 空 ? 一次性路径（created_at 解析 → 计划日 = created 当日 or +1（创建时刻已过设定时分）/ 计划日 < 今日 → 已过期不触发） : 星期命中。触发去重键 `"YYYY-MM-DD HH:MM"`（HashMap<id, String>，仅内存——永久豁免条目延续）。过期禁用：装载时对一次性且计划日 < 今日者 enabled=false + warning。
**F. Clock 抽象（可测性核心）**：`pub trait Clock: Send + Sync { fn now(&self) -> DateTime<Local>; }`；`RealClock`（chrono Local）/ `VirtualClock(Arc<Mutex<DateTime<Local>>>)`（测试可拨动）。AlarmManager 调度任务与全部触发单测经 Clock 注入——**杜绝真睡眠测试**。
**G. rodio 音频**：`fn play_preset(p: PresetSound)`（频率/次数/间隔三元组表从 Python _PRESET_SOUND_CONFIG 导出为常量，rodio Source 生成正弦段拼接）；`fn play_file(path)`（rodio Decoder，mp3/wav）。
**H. 统一城市表 schema**：`config/static/world_cities.json`：`[{ "name": "北京", "tz": "Asia/Shanghai", "lat": 39.9042, "lon": 116.4074, "region": "east-asia" }]`（40-60 城，IANA 逐条经 chrono-tz 解析校验后方可入库）；检索 `fn by_name / fn all_names`。
**I. PL012 验证流程**：1. 出入清单落档后逐字段跑 lunar_samples 全量（366 天字符串全等）；2. 节气边界日 ±1 断言；3. 2035 年降级空表不崩；4. Alarm 用例全集 = Python test_alarm_service 18 用例行为逐条移植（跨天顺延/编辑重复拒/复活防护/装载截断）；5. VirtualClock 拨到触发点断言 AlarmTriggered 恰发一次；6. holidays 全年断言；7. 全部夹具一次全跑清单入档。

**J. PL012 完成记录（2026-10-16，全 11 条收口）**

I 节七项验证全过：**95 测试全绿**（81 单测 + 14 夹具集成）+ CI 四关卡 ALL_GREEN（clippy 零警告）。夹具断言计数清单：time 47 向量位级 / config 默认+往返+22 脏值+损坏+未知键 / weather 61 样本（35 收 26 拒）+ 展示文本三态 / **lunar 365 天 × 十字段逐字段全等 + info_str 逐字符全等 + chinese_date 全等 + 24 时辰探针** / data 三表全量 + 城市表 50 城 tz 全解析；闹钟域 Python 用例集移植：跨天顺延/编辑成重复拒（排除自身 id）/created_at 非法不复活（FIX003.8）/装载 11 截 10（FIX004.15）/过期一次性禁用（FIX004.14）/同分钟去重/星期命中；调度 VirtualClock 三阶段拨钟（前一分不触/触发恰一次+一次性禁用回推/同分钟重拨不重发）。

**执行偏移登记（PL012）**：

1. 时间解析实测基线：Python `time.fromisoformat` 对 "9:30"（单位数小时）实为**拒绝**——x.progress 任务文本「"9:30" 补 :00」与实测不符，Rust `parse_alarm_hhmm` 以 Python 为准（两位小时严格位宽；无冒号补 ":00" 后仍须合法，"0930" 拒绝）
2. repeat_days 布尔语义：Python 实码 `isinstance(day, bool): continue` 为**剔除**（任务文本「[true]→[1]」错误，那是穿透防御注释的本意），Rust 同为剔除
3. lunar-rust API：`solar::from_ymd`（模块级自由函数）+ `SolarRefHelper/LunarRefHelper` trait；chrono 0.4.45 `NaiveDate::year` 固有方法私有须经 `Datelike` trait
4. rodio 0.23 API 与 plan 预想（OutputStream/Sink）全变：`DeviceSinkBuilder::open_default_sink` + `mixer::Mixer`（Arc 克隆）+ `Player::connect_new/append/detach`；声道/采样率为 NonZero 类型；新增 `core/src/audio.rs` 挂 lib（plan 工程树未列，登记）
5. world_cities 落位 50 城（40-60 区间内），放 config/static/、加载器在 data/world_cities.rs（include_str 路径跨约定，登记）
6. holidays.json：门控对齐 Python `if holiday_detail[0]`（初版漏门控多导 19 个调休补班日，自校验发现后修正）；2024-2026 共 89 天（28/28/33）；导出器 `.archived/export_holidays.py`（年末维护重跑即 y.problems#8 的根治路径）
7. 农历缓存承接位置修正：PL011 注记「interface 层承接」改为 **TimeDilation 模型内 Mutex 秒级缓存**（与 Python `_lunar_cache` 同构）；TimeInfo 扩 chinese_date/lunar_info 两字段（#[serde(default)] 向后兼容）
8. 闹钟调度关停：Quit 仅杀主循环会令调度任务持 evt_tx 悬挂（recv 永不闭合——测试实证卡死）→ `tokio::sync::watch` 保态关停信号双任务同退
9. 闹钟随 AppInterface 构造自配置装载（Python 由 UI 显式 load_alarm_dicts，Rust 内聚；登记）；一次性触发后自动禁用+回推为 PL012.07 编排定案（Python 无此自动禁用——UI 编排差异，任务文本定案）
10. 财税合规类:gen_id 用 pid×纳秒 xor 8 位十六进制替代 uuid4[:8]（同形态无 uuid 依赖）；now_iso 微秒为 0 省略段对齐 isoformat

**豁免清单复核（PL012.11，按 Rust 实现现状逐条标注）**：

- **延续 9 条**：_last_triggered 仅内存（Rust 同 HashMap 内存态）；alarm enabled 双重检查（保持冗余防御）；weather 重定向拒后按网络错重试（reqwest Policy::none 同语义）；临时目录整目录放行（file_io 同依据）；原子写无 fsync（同）；replace 不清同 id 去重键（语义同）；干支按立春分界（lunar-rust 默认口径，夹具全年实证）；哔声 200ms 常量（PRESET_BEEP_DURATION_MS）；条件豁免 2 条延续——tmp 仅 pid 竞态（触发条件不变）、tick 钳 1ms 仅 rate>1000 可达（触发条件不变）
- **core 域消解 12 条**：DNS rebinding TOCTOU（SSRF 结构性防线）、_weather_cache 无锁（Mutex）、lunar 库异常上抛（lunar-rust 无异常面）、PyQt6 入 utils（core 零 GUI CI 强制）、audio GC 疑虑（rodio 显式持有）、dataclass 未知注解放行（Option<Value> 显式 match）、get_type_hints 重解析（无此机制）、save TypeError 穿透（serde 不可能失败）、config.json 分类丢弃（映射表不迁移）、get_alarms 内层共享（Vec<Value>/Alarm Clone 深拷贝）、空 **init**.py（形态不存在）、r_cap 量纲留待 PL013.05 WGSL 移植时按新管线评估（归 UI 侧重评）
- **UI/监控域 16 条随 PL013-015 落地重评**：monitor 三条（PL013.12 panic hook/tracing 落地）、Qt 回调/GL 七条（PL013 玻璃管线）、托盘/主窗四条（PL013/015/014）、clock_panel 动画一条（PL014）——Python 版定案理由随 UI 重写失效，届时按 egui/wgpu 实现重评
- 豁免清单本体（第 130-179 行）不改写——Python 版豁免对归档代码仍然有效，Rust 侧结论以本节为准

#### PL013 详细方案：egui 外壳与玻璃地基

**A. App 主结构与主循环（window.rs + bus.rs）**

```rust
pub struct AppHandle {
    iface: Arc<AppInterface>, cmd_tx: Sender<FrontendCommand>, evt_rx: Receiver<BackendEvent>,
    state: UiState,                    // 全部 UI 状态（当前页/主题态/hover 态/各页临时输入）
    glass: GlassScene,                 // Rc<RefCell>（egui 单线程，无需 Mutex）
    theme: Theme, pages: Pages, nav: NavRail, settings_pop: SettingsPop,
}
impl eframe::App for AppHandle {
    fn update(&mut self, ctx, frame) {
        while let Ok(evt) = self.evt_rx.try_recv() { self.state.apply(evt); }  // ① drain 事件
        self.nav.ui(ctx, &mut self.state);                                     // ② 导航（发命令经 cmd_tx）
        self.pages.current_mut().ui(ctx, &self.state, &self.cmd_tx);           // ③ 当前页
        ctx.request_repaint_after(self.state.next_deadline());                 // ④ 节奏：Tick 间隔与动画期取短者，空闲 1s 兜底
    }
}
```

**B. WGSL uniform 布局（与 Python GLSL 一一对照，painter.rs 组装）**
`uniforms { u_res: vec2<f32>, u_count: u32, u_rect: array<vec4<f32>,16>, u_radius/u_refr/u_sel: array<f32,16>, u_tint: array<vec3<f32>,16>, u_top/u_bottom/u_glow_a/u_glow_b: vec4<f32>, u_glow_a_pos/u_glow_b_pos: vec2<f32>, u_glow_a_rad/u_glow_b_rad: f32, u_accent: vec3<f32>, u_time: f32, u_lift: f32 }`——键名/语义/默认值与 ui/gl/shaders.py 对照表落档（PL013.05 交付物），SDF/覆盖判向/预乘逐行移植，**每移植一条对照 t.hint HINT002 勾销一条**。
**C. GlassScene（surface.rs）**：`struct GlassScene { surfaces: Vec<GlassSurface> }`（id 排序即绘制序，无 HashMap——Rust 侧 Vec 线性检索 16 面内足够且保序）；`register/unregister/set_visible/set_selected/update_geometry/touch` 契约与 Python 同名同语义；touch → `ctx.request_repaint()`（egui 版直连重绘，等价 FIX004.7 hook）。
**D. 渲染断言探针（PL013.07）**：offscreen 渲染 → 读回像素（wgpu buffer→cpu）→ 分区采样断言（面内外色差 ≥12、rim 增量 ≥60、金晕底/紫晕顶、背景 alpha 微黑档 0.08-0.22）——**阈值直接沿用 Python 版探针实测基线**，脚本 `rs/tools/render_probe.rs`（cargo bin），CI 可选跑。
**E. theme.rs 映射表**：ui.json 键 → egui 对象（colors.primary→selection/hover 色、radius.*→Visuals.window_rounding/menu_rounding、scale.*→FontId::new、glass.*→玻璃 uniform 默认、field.*→光场 uniform）；`Theme::apply(&mut ctx)`；三态偏好经 SetTheme 命令持久化。
**F. PL013 验证流程**：1. cargo run 空窗退出码 0；2. bus 单测（命令往返 + fake Tick 驱动 state 变化）；3. 字形截图（中文/数字等宽断言）；4. Acrylic 截图对照 + 失败注入降级；5. render_probe 全阈值 PASS；6. 改 token 值 → 截图 diff 断言跟随；7. 导航切换状态断言；8. 空闲期 repaint 计数 = 节奏值（无忙转）。

**K. PL013 完成记录（2026-10-17，全 13 条收口；当日审计复核修复后定稿）**

F 节八项验证全过：真窗 exit 0/bus 单测/字形 AI 读图（无 tofu）/Acrylic 截图透出 + 失败注入/render_probe 五断言全 PASS（rim 74≥60）+ 破坏注入即红（22<60）/导航切换截图/帧计数探针静置 5s=50 帧恰中预期（零忙转）。**119 测试全绿**（app 24 + core 81 + 集成 14）+ **clippy `-D warnings` 零错误**。

**审计复核修复（2026-10-17 二次收口）**：审计独立复核发现 9 项缺口已全部修复——①clippy `-D warnings` 实为 9 错（早前"零警告"系未带 -D 的不实证）全修；②等宽断言补实做（tools/clock.rs galley 宽度，**实发现 Bahnschrift 可变字体在 egui/ab_glyph 下数字 advance 非等宽**（83.25 vs 124.53px，差 50%，与 Qt 版行为不符）——等宽方案为观感决策点留 PL014.01 用户定夺，现阶段断言收敛为 layout 确定性 + 差值探针）；③设置浮窗"点窗外关闭"补实做；④nav 点击路径状态单测补（apply_nav_frame 抽取）；⑤**accent 硬编码金色清除**——统一消费 colors.primary token（theme::accent_rgba 单源，GL u_accent 与导航共用）；⑥**nav 几何 token 化**（NavGeom::load 消费 nav_rail_* 五键，硬编码常量清除）；⑦interface 双 tokio 任务补 join panic 监控（不静默）；⑧5 文件 `// ===== 说明区` 补齐；⑨render_probe clippy 修复（recv panic 语义/drop Copy）。

**执行偏移登记（PL013，API 大版本实测适配）**：

1. **eframe 0.37 App trait 重构**：`update(ctx, frame)` → `logic(ctx, frame)`（每帧先行、隐藏期也调用——drain 唯一入口）+ `ui(&mut Ui, frame)`（面板挂 Ui 而非 Context）；on_close_event 移除 → `input.viewport().close_requested()` 检测
2. **egui 0.37 样式体系重构**：Color32 移除 `from_rgba_unpremultiplied`（全预乘）——FieldTokens 改存非预乘 f32 数组（shader parity 语义直传）；Rounding→CornerRadius(u8)；Visuals 圆角字段更名 window_corner_radius/menu_corner_radius；双主题并存（set_theme(ThemePreference::System/Light/Dark)——**System 跟随内建，替代 Python 手工跟随**）
3. **wgpu 30 API**：PipelineLayoutDescriptor（bind_group_layouts 为 Option 数组 + immediate_size）/VertexState·FragmentState（entry_point Option + compilation_options）/RenderPipelineDescriptor（multiview_mask）/RenderPassDescriptor（multiview_mask + depth_slice）/PollType::Wait{submission_index,timeout}/get_mapped_range 返 Result/create_buffer_init 移 util::DeviceExt
4. **egui-wgpu 0.37**：Callback::new_paint_callback + CallbackTrait（prepare/paint）+ CallbackResources = TypeMap——**条目需显式 insert 后才可 get_mut**（真窗首帧 panic 实证）；PaintCallbackInfo 来自 epaint
5. **Acrylic 关键发现**：无 DwmExtendFrameIntoClientArea 底座直接覆写 SYSTEMBACKDROP → **窗口不可见**（DWM 合成异常，真窗实证；Python 版经 qfw setMicaEffectEnabled 隐式带底座）——补 1px 底边扩展后恢复；MARGINS 在 windows crate 的 Win32::UI::Controls（非 Dwm 模块）；句柄链路 Frame→HasWindowHandle→WindowHandle→From→RawWindowHandle（0.6.2 特殊设计：window_handle 递归返自身）
6. uniform 尺寸实算 1168（73×16 对齐）；tint 打包进 radius 数组 yzw 通道（省一个 array<vec4,16>）
7. render_probe 采样点：rim 峰在面内侧 ~1.3px（0.002uv×宽）——外侧采样曾误红，实测修正
8. 页面避让 rail：Margin 字段 i8（180 超界）→ CentralPanel margin 24 + horizontal add_space(156) 横向占位
9. 帧计数探针：ACCELWORLD_FPS_PROBE=<秒> 环境变量 → 静置 N 秒打印 REPAINT_COUNT 并自动关窗（run_with_counter 注入 probe_close_secs）
10. 待查项（登记 y.problems）：CloseMainWindow 偶发失效（强杀兜底）；with_position 定位实际落点与 token 偏移（winit 行为）；GPU 热释放后紧接启动的一次性黑窗竞态（不可复现，单实例复现正常）
11. 复用备注：nav Area id 用 Id::unique(source)（Id::new 已弃用）

#### PL014 详细方案：五页功能落地 + 设置浮窗

**A. Page trait 与页面状态**

```rust
pub trait Page { fn ui(&mut self, ctx: &egui::Context, state: &UiState, cmd: &Sender<FrontendCommand>); }
pub struct Pages { current: PageId, clock: ClockPage, countdown: CountdownPage, world: WorldPage, weather: WeatherPage, alarm: AlarmPage }
// 各页自持临时输入态（如倒计时弹窗草稿），持久态一律在后端（UiState 只是后端快照）
```

**B. 倒计时数据迁移（serde 兼容双格式）**

```rust
#[derive(Deserialize)] #[serde(untagged)]
enum CountdownValue { Legacy(String), List(Vec<CountdownTarget>) }   // 旧单值 → 迁移为列表首项
pub struct CountdownTarget { name: String, at: DateTime<Local> }
```

迁移在 settings load 后处理一步完成并回写；默认目标（列表空时）= `next_spring_festival(now)` 动态派生（lunar 农历正月初一 → 公历），UI 只读不落盘（根治 y.problems#8）。
**C. 节日派生算法**：`fn year_chips(now) -> Vec<Chip>` = holidays.json 法定节日（当年+次年各取未过项）+ lunar 传统节日计算（春节/元宵/清明[节气法]/端午/七夕/中元/中秋/重阳/腊八/除夕，逐个的 lunar 日期规则表落档）→ 合并去重 → 按日期排序 → 截未来一年内。
**D. 天气 DTO 扩展**：`WeatherData { current: Current, hourly: Vec<HourlyPoint>, daily: Vec<DailyPoint> }`；请求参数追加 `&hourly=temperature_2m,precipitation_probability&daily=temperature_2m_max,temperature_2m_min,sunrise,sunset&forecast_days=7`；解析对新增字段同样 null/缺字段拒绝纪律。
**E. 闹钟快捷换算**：`fn quick_target(minutes: u64, now) -> AlarmDraft`（now+minutes → HH:MM + created_at=now，一次性 repeat_days 空——跨午夜由既有顺延语义自然覆盖）。
**F. PL014 验证流程**：每页 = ①纯函数单测（对 Python 用例移植）②虚拟数据渲染截图断言 ③交互走查三件套；六页过完跑 135 用例行为映射表核对（PL014.16 交付物：Python 用例编号 → Rust 测试名对照清单）。

**L. PL014 完成记录（2026-10-17，全 16 条收口）**

F 节验证全过：**145 测试全绿**（app 40 + core 87 + parity 集成 18）+ clippy `-D warnings` 零错误。分域清单：

- tools 纯函数（.01）：split_lunar_info 三段拆分（FIX004.3 无"拜"回归）/progress_bounds/format_hms/fmt_percent/format_repeat_display/format_sound_button_name（Python test_ui_tools 用例逐条移植）/parse_target_text 三格式/format_remaining
- widgets（.02-.04）：GlassCard（注册幂等/选中两值化 FIX004.4 平移/减号响应区几何锚定）/Chip（elevation 5 契约）/ring（progress_to_arc 含 0/100 边界钳制 + 48 段折线逼近弧——Painter::arc 已移除）/slider（ratio_to_rate 0.1 步进/零进度整圆定案/旋钮浮点居中）
- 倒计时域（.06-.08）：CountdownTarget 模型 + Legacy 迁移矩阵六用例（19/16/10 位/空/非法/新格式优先）/year_chips 三年夹具 parity（lunar-python 同规则 39+10+10 条）+ next_spring_festival 五用例 + 清明漂移抽查；pages/countdown（hero/网格/减号/加号 validate_add 校验）
- 天气域（.11-.13）：HourlyPoint/DailyPoint DTO + 请求参数扩展 + 同纪律拒绝（null/错型/长度）/缺键→空序列向后兼容（Python 快照 parity 保持——偏移登记）；pages/weather（当前卡/逐时 24 横条/七日/城市切换 chips/强制刷新）
- 世界域（.09-.10）：now_in_tz 纯函数（chrono-tz DST 表驱动）+ 城市矩阵（昼夜指示/点卡选基准/减号 ≤1 禁用/候选下拉 = 全表−已添加）
- 闹钟域（.14-.15）：quick_target 换算（15min@23:50→次日 00:05 一次性/240min 跨日）+ 四快捷按钮 + 自定义添加 + 列表行卡（开关/删除/重复文案）；**IME 组合事件模拟**——ImeEvent::Commit 与 Event::Text 双通路 InputState 可读断言（run_ui 全渲染 pass 测试环境 textures delta 崩溃——收敛为 InputState 层，实证登记）

**执行偏移登记（PL014）**：

1. untaged 双格式改为显式双字段（countdown_target 旧串 + countdown_targets 列表各自 Option<Value> 装载）——语义等价且校验粒度更细，无 untagged 歧义
2. weather hourly/daily **键缺失→空序列**（非 Err）：Python 0.6.0.0 快照无此键，严格拒绝会破坏 61 样本 parity——键存在时 null/错型/长度不一致仍全严拒绝（任务文本"缺字段→Err"收窄为此，偏移登记）
3. weather series 提取的 SeriesMissing 键名参数需 'static——literal 常量传参
4. 节日夹具三年份（2026/2027/2028）：2027 年中窗口跨至 2028 春节（次轮正月初一），两年份夹具不完备
5. IME 模拟收敛为 InputState 层：run_ui 全渲染 pass 留未处理 textures delta（0xC0000409 崩溃）——TextEdit 消费链路由 egui 自带测试覆盖
6. 页面输入态（countdown_draft/alarm_draft）挂 UiState——各页自持临时输入态的 trait 定案延续
7. ring 弧线 48 段折线逼近（egui 0.37 移除 Painter::arc）；半径 40+ 弦差 <0.1px 观感真圆
8. 法定+传统合并定案：传统名覆盖法定同日（夹具实证：春节正月初一覆盖元旦跨度重合日——无观察差异）
9. 135 用例映射表（PL014.16 交付物）落 .archived/tests_migration.md（Python 用例名 → Rust 测试名逐条对照，无对应者标注原因）
10. **天气域收敛单城（A005 #4 修复，2026-10-18）**：PL014.13 规划的"多城市增删（AddWeatherCity/RemoveWeatherCity + 持久化 weather_cities 列表）"从未接线（命令零发送零处理、UiState.weather_cities 无写路径），且 Python 0.6.0.0 侧天气本就是单城市模型（配置仅 last_city，`user_config.json` 无多城字段）。按"不长期保留废弃方案"删除两个死协议变体与 UiState.weather_cities/weather_cities_view，改以 `SetWeatherCity(String)`（命令 match 改穷尽，新增变体不接线即编译失败）+ 天气页城市选择器提供换城并持久化 last_city——功能等价于 Python 单城语义且可换城，PL014.13 任务文本的多城承诺作废

#### PL015 详细方案：系统集成与收口

**A. 托盘**：tray-icon 菜单树（显示窗口/隐藏到托盘/分隔线/当前倍率 x.x[只读，随 Tick 节流更新]/退出）；菜单事件与左键双击 → TrayCommand（主线程每帧 drain 归一）；关闭按钮 → 隐藏驻留（CancelClose + Visible(false)，对齐 closeEvent 语义），托盘"显示窗口"恢复；悬停文本 = 加速时间 + 倍率（Tick 更新，节流 1s，文本未变跳过）。
**B. 热键与通知**：global-hotkey 注册三组（保存/退出/主题循环，键位 base.json shortcuts token 读入），事件 → HotkeyKind 归一后转命令；主题循环 Auto→Light→Dark→Auto。WinRT 通知封装 notify(title, body)，闹钟触发/配置保存失败两调用点经 bus.rs 旁路接线（静音避免与铃声双声）；平台能力失败一律降级日志不崩。
**C. 版本单源**：app 侧 `build.rs` 读 `rs/config/static/base.json` 的 version → `env!("ACCELWORLD_VERSION")` 编译期注入（工作区相对路径防穿越读取）；lib.rs 暴露 compiled_version()，窗口标题/关于页/托盘 tooltip 统一经运行期 Static 读取，代码零版本字符串；单测锚定编译期 env 与运行期 base.json 两路 parity。
**D. 文档迁移清单**：AGENTS.md 重写为 Rust 房规（镜像映射表/注释房规 ///+//!+说明区/零硬编码 token/CI 四关卡/渲染质量门）；README 重写（Rust 构建与运行）；w.study 重做项目分析（RS 版）；x.progress/y.problems/z.plan/m.milestone 原文件续写；t.hint.md 补 Rust 侧教训节。
**E. 收口口径（用户定案 2026-10-17）**：不做人工走查、不做定版仪式；PL015 以四关卡全绿（fmt/clippy/test/依赖树）+ 自动化验收（版本单源 rg、托盘隐藏→恢复→退出真窗探针、离线渲染断言探针）收口。已知遗留登记 y.problems，视觉观感类微调归后续 UI 雕刻阶段。

## 附录 UIR2：子夜星图视觉重塑方案（2026-10-24，用户定案全盘推倒重来）

> 触发：用户「现在的UI太烂了，不符合设计，可以全盘推倒重来」+ 新装 better-* 设计技能族组合执行。
> 方法：better-interface 六域编排（accessibility/writing 两域按 egui 无 DOM/中文界面边界记 Not reviewed）+ better-colors 对比度精算纪律 + better-typography 字阶纪律 + better-layout 间距纪律 + better-ui 打磨值 + frontend-design 反默认校准。

### 审查结论（代码/token 层证据）

| 严重度 | 域         | 发现                                                               | 处置                                    |
| ------ | ---------- | ------------------------------------------------------------------ | --------------------------------------- |
| HIGH   | colors     | text_dim #626979 卡面 2.85:1 失效（日期/走时/刻度等正文级信息）    | meta 层 #8A8774 重设（卡 4.79/窗 5.08） |
| MEDIUM | colors     | text_soft 与 text_muted 仅差 1.28:1 同职重叠；primary 键名非角色化 | 五层文本重构 + accent/track 角色命名    |
| MEDIUM | typography | 字阶 12 键含重复值（16×2/12×2）、1px 级邻差无梯度                  | 8 键收敛（72…12，无重复值）             |
| MEDIUM | layout     | 卡内边距 14/16/10 三种魔法数；间距 6-20 散值无阶                   | spacing 域 + card_pad token             |
| MEDIUM | ui         | 删除钮（倒计时/世界/闹钟）悬停才显形——破坏性操作无可视线索         | 常显 meta 色、悬停朱砂                  |
| LOW    | design     | hero=大数字+小标签+强调徽标；近黑底+单暖强调=生成式默认聚类        | 方向重定（见下）                        |

### 设计定案：「子夜星图」

- 概念：App 的内容本质是中式历法天文（农历/节气/月相/世界走时）——取敦煌星图夜色为底、雄黄金为星，仪器刻度为结构语言。
- 色板：黛蓝 ramp（窗 #0F1420/侧栏 #0B0F19/卡 #141A29/悬停 #1A2135/发丝 #232C44/选中 #2A3552/轨 #303C5E）+ 暖米白文本五层 + 雄黄金 #E8B544 + 朱砂 #EE7265；全矩阵 ≥4.5:1（.temp/contrast_check.awk 实测矩阵在案）。
- 签名元素：星轨刻度（时钟页 48 道刻度日进度标尺——整点高/半点矮，已过金/未至轨）——boldness 集中一处，余皆克制。
- 字阶：hero72/display40/time_lg28/time_md22/time_sm18/body_lg16/body14/meta12；间距阶 xs4…xxl32。
- chip 56px 双行 → 32px 单行安静徽标；闹钟行卡补发丝描边。

### 验证

四关卡 ALL_GREEN；测试 192（app 61+bin 1+core 110+parity 20，净增 3：tiers_distinct/spacing_monotonic/tick_height_alternates）；截图探针六帧 exit 0；像素采样实证（System.Drawing 采 PNG：侧栏 #0B0F19/内容 #0F1420 精确命中，标题栏 DWM 钉色 #0B0F19 一致）。人工走查遗留：观感终审按房规留用户桌面走查（本会话模型无视觉通道，未做截图目检——像素采样为渲染实证替代手段）。

### 附录 UIR2 补录：二轮精修（2026-10-24，V0.6.1.5）

按 better-* 复检二轮：①实际渲染对精算补测——文本对全绿，非文本三处不足（未过刻度 1.69:1 → 新键 tick_idle #55648A 达 3.13:1；发丝 1.33 → #33406A 1.82，登记设计选择；egui 默认 weak 占位 3.06 → 对齐 muted 层）；②better-layout 纪律修正——倒计时/世界组间距 ≥2× 组内距、倒计时加号行随可用宽分宽（最小窗 340px 内容区溢出修复）、闹钟行标签截断加省略号并以悬停 tooltip 给全名回路；③better-ui 高频交互纪律——侧栏/快捷 chips 补按压态（靛底即时反馈）；④星轨刻度数随宽度自适应（24..48 取偶）。验证：四关卡 ALL_GREEN、测试 194、截图六帧、像素复采精确命中。

### 附录 UIR2 补录三段：三轮精修（2026-10-24，V0.6.1.6）

better-layout「结构撑到破为止」窄窗断点：倒计时卡 2→1 列（>380 阈，卡内元素碰撞处）、世界磁贴 3→2→1 列（480/300 阈）；时钟 hero+徽标组合宽超限时 hero_fit_scale 按比例收号（下限 0.55）。交互可供性：全部自绘点击目标（导航/磁贴/开关/删除/chips/图标按钮）补 PointingHand 指针对。签名元素贯穿：天气曲线 3h 标注点改 2×6 金刻度（星轨语言回响）。验证：四关卡 ALL_GREEN、测试 197（+3 断点/收号纯函数）、截图六帧。

### 附录 UIR2 补录五段：开创性重构（2026-10-24，V0.6.1.7）

用户定案「不是修修补补，要更开创性」——结构本体动刀：①侧栏导航废除，时钟从五页之一升为恒驻主仪（住与查的分离：主仪是「住在里面」的仪表，倒计时/世界/天气/闹钟是「查阅」用的右侧抽屉，开合只缩让不退场）；②双环星轨仪——外环现实一日 96 刻度（白游标）、内环加速一日 48 刻度（金游标），时间膨胀画成两个转速不同的同心环（角差即膨胀读数），中心等宽 hero+×徽标；③底部仪器坞图标导航（egui Panel::bottom + icon_button 复用），设置浮窗重锚右下。几何全纯函数（day_fraction/day_angle/polar/dial_diameter）。验证：四关卡 ALL_GREEN、测试 198、截图六帧、像素实证（坞带白为已知 PrintWindow 底部伪影——内容停界+浮窗锚位佐证占位）。

### 附录 UIR2 补录六段：双环否决与单环双针迭代（2026-10-24，V0.6.1.8）

用户走查否决双环星轨仪（「双层没有任何意义，内外都是一样的」）——判定准确：两条刻度环形异义同，膨胀读不出来。当日迭代为**单环双针**：一只 24 小时刻度盘，金长针=加速此刻、灰细针=现实时刻，两针同盘速差即膨胀（20x 金针肉眼疯转）；刻度环退为纯量尺，废除与指针同义重复的已过段填金（含义唯一原则：刻度=尺、指针=数据）。钟表本源语法，零学习成本。验证：四关卡 ALL_GREEN、测试 198、截图六帧。

## 附录 PL016：UI 审核精修方案与执行记录（2026-10-27，V0.6.2.0）

> 依据：历史 UI 审核报告 §五（2026-10-27 首轮，外部评审@7083456，taste-skill/gamedev/kinetics 量规）——用户定案「全部 15 条落实、裁决自主」。P0 金针采纳方案 a（加速日进度归一：金针一圈=一个加速日，与灰针同构可比）；最小窗一条复核确认已由 FIX008/009 覆盖关单。
> 实现要点：天气磁盘缓存（exe 旁 weather_cache/，StaleServed 回退 + 失败保留旧值）；破坏性两步确认（armed 态 Check 图标，4s 超时）；键盘焦点环 + 滑杆方向键步进（400ms 去抖落盘）；motion 令牌段 + 阻尼谐振子弹簧（tools/motion.rs）承载三级动效（闹钟脉冲/抽屉过冲/hover-按压）+ 减少动效开关；手写应用内 toast（egui-notify 无 0.37 兼容登记）；egui_plot 0.38 曲线图化（无 chrome）；MiSans 子集内嵌（5.6MB，Bahnschrift 保留）；ui.json design 行承载黛蓝/开关金辩护。
> 验证：四关卡 ALL_GREEN + 测试 203 + 截图六帧 + 像素实证 + MiSans 加载日志实证。截图三轮目检（审核 §五流程）因会话无视觉通道转为用户真机走查。

### 附录 PL016 补遗：审核报告二次核对（2026-10-27，PL016.13-.15）

逐条对照 UI 审核报告 §五 复核：15 条意见主体已落实；抓到四处遗漏/待登记——①图表无 chrome 口径的「网格线 3–7 条淡线」被矫枉过正全关，补 4 条横向淡线；②egui_flex 条件项（布局复杂化再引）未触发登记；③闹钟启用态位置冗余（滑钮位置为主信号）固有在位登记；④脉冲时长 0.08s 建议落地为 600ms 三闪（token 可调，设计选择登记）。唯一移交项：§五.3 正式三轮截图评审需视觉通道，截图已产出待用户走查/多模态会话。

### 附录 PL016 三轮：整体 UI 复审新增三条（2026-10-27，PL016.16-.18）

按 better-interface 流程对全 UI 复审（域覆盖 layout/typography/colors/ui；accessibility/writing 因技能未装 Not reviewed）：15 条审核意见全数落实确认后，另发现三条新问题并当日修复——①天气 hero 行固定像素偏移（最小窗宽 520 下现象文字被推出缘外，HIGH）：hero_anchors 相对布局 + ellipsize_to 截断，宽抽屉逐像素保持原节奏（104/214），窄时随温度右缘回退；②截图探针时序缺陷（MEDIUM）：PrintWindow 在 update 内读上一帧 present + 探针环境低帧率 → 六帧两对哈希重复、04/05 名实错位，countdown/world/settings 从未有有效截图——改两段式（切页 1.6s 结算窗 16ms 提频再采），弹簧 dt 钳 [1/240,1/30]（motion.rs）在稀疏帧下动画按帧数爬行为叠加因素（数值发散已排除）；③Wind 图标 14px 辨识度坍缩（LOW）：几何线距 0.24r→0.35r 对齐 Lucide 疏密 + 调用点 18px。复审借 analyze_image 视觉模型看图（四帧有效截图起步、修复后六帧全验）——PL016.15 的截图评审通道自此打通；对比度复算 muted 6.35:1 / meta 5.12:1 达标。验证：四关卡 ALL_GREEN + 测试 207（+4）+ 探针复跑六帧哈希全异 + 视觉复核（「晴朗无云」不裁切、风图标可辨、设置浮窗首次入镜）。

> 遗留移交：纯键盘六页走查、断网缓存角标/闹钟脉冲/toast/减少动效真机走查（延续 PL016.15 口径，用户桌面终审）。

---

## 附录 PL017：UI 结构重排——从「空场」到「仪表」（2026-10-28 立项/实施，V0.6.3.0 → 补收口 V0.6.3.1）

> 依据：历史 UI 审核报告合并稿 §四（2026-10-28 只读复审，HEAD `a90adbc` / V0.6.2.2；六页 × 三档窗口 + 窗口几何实测 + 对比度矩阵 + taste-skill / better-* / game-ui-ux / game-feel / icon assets / kinetics 量规）。
> 用户定案（2026-10-28）：**不要 worktree**；按 AW 既有 PL / x.progress / z.plan 规范直接立项；「不要怕重构，整个项目现在非常难看」——允许重排骨架、主仪版面、抽屉页、字体与组件；保留 core 与命令/事件总线。
> 本方案是 PL016 之后的**结构性重排**，不是又一轮精修。PL016 的星盘身份、令牌体系、文本对比度、等宽数字、命令总线全部保留；PL016 的「不建议完全重新设计」结论由 UI 审核报告合并稿 §四（2026-10-28 复审）撤回。
> 版本：目标里程碑 **V0.6.3.0**（结构性重构；2026-10-28 用户定案，非 0.7.0.0），补收口 **V0.6.3.1**；执行期按 AGENTS「feat/refactor 提交 bump patch」逐次递增，定版号提交前由用户定夺。
> 非目标：不改 core 业务语义、不改 `FrontendCommand`/`BackendEvent` 协议、不引新 GUI 依赖（字体/图标资产除外）、不做浅色主题/多语言/打包、不执行 git 写操作。

### 一、诊断：三个系统性根因

1. **壳层没有边界**：窗口可大于屏幕（实测外框 1938×1370，屏幕 1920×1080，dock 落在屏外）；抽屉没有 PageHeader/Footer，倒计时/世界的添加控件在 ScrollArea 之后被挤出；天气无 ScrollArea；520×420 两栏硬挤，星盘 hero 与日期重叠。
2. **主仪没有版面**：星盘固定上限 440 且贴顶，滑杆全宽 24px，chips 偏左，窗口越大空白越多；中心读数与指针互相穿越；双针在数学上恒等（金针 = 墙钟秒/86400 = 灰针），核心卖点不成立。
3. **设计系统没有层级**：只有 MiSans Regular，无字重；金色同时承担导航/滑杆/开关/悬停/焦点等 8 种职责；输入框边界 1.10:1、滑杆轨 1.69:1；设置是三行“关于”卡；标题栏带版本号且无窗口图标。

完整证据与行号见 UI 审核报告合并稿 §4.3–§4.5；本方案只记录“怎么改、怎么验”。

### 二、设计定案（默认方案，待用户逐项拍板见 §五）

**2.1 壳层**

- `StageHeader 48`：左 `★ 加速世界` 16/600 + `子夜星图` 12 muted；右日期/农历 12。产品名不再只存在于原生标题栏。
- `Stage`：内容最大 1080×720，水平/垂直居中；窗口背景保留 `#0F1420`，可加 12–20 个 8–12% 星点（P2）。
- `Dock 64`：居中浮动 pill（约 560×64，`card_bg` + `border_strong`，radius 16）；5 项=16px 图标 + 11px 标签；选中=ink + 2px 金下划线/小点（不填金块）；齿轮在同 pill 右端，1px 分隔。
- `Drawer 384`（900–1200；≥1200 取 400）：`PageHeader 56`（标题 20/600 + 副标题 12 + 关闭 ×+ 一个主操作）→ `ScrollArea` → `Footer 64`（常驻添加/主操作/数据源）。
- 设置改为独立 `Settings sheet`（360–420 宽，右侧或居中），含标题/关闭/分区/开关/关于；不再是 `title_bar(false)` 的三行浮窗。

**2.2 主仪**

- 星盘直径随 `min(可用宽, 可用高)` 缩放 360–560；垂直居中，不再贴顶；上限从 440 提高，大窗不再“小盘大空”。
- 双针语义：金针 = **加速时刻的 24h 时针**（`custom_time` 对 24 取模，含分秒），灰针 = **现实 24h**；两针之间画金色弧（膨胀差），盘下加 11–12px 图例 `金 加速 · 灰 现实`。数字仍显示 `35:30:48 · 第 2 天`，避免“33 点”歧义；若用户否决，退化为**删除灰针**、金针标注“加速日进度”，绝不保留两个恒等针。
- 读数带（盘下，推荐）：`加速 35:30:48 / 第 2 天` 64 Bahnschrift；`现实 04:55:52` 24；`×7.2` 16 金；两栏 1px 分隔；数字 tabular。
- 倍率控制：360px 短条，轨道 6px，旋钮 16px；两端 `1×`/`20×`，上方 `倍率 ×7.2`；金色只保留小填充/旋钮，不再全宽 24px 大金条。
- 农历/月相/财神：一条 12px meta 行（可换行），不用三个盒子；信息回归注脚。

**2.3 响应式与窗口**

- 断点：≥1200 drawer 400/盘 520；900–1200 drawer 384/盘 440；760–900 drawer 340/盘 360；<760 **紧凑模式**：抽屉页全宽（隐藏盘），时钟页 280 盘 + 数字读数；dock 保留。
- 窗口：默认 960×640；`max_inner 1200×820`；`min_inner 760×520`（若做紧凑模式可保留 520×420 但必须走 compact 分支）。启动时把存档 `(x,y,w,h)` 夹到当前显示器工作区（四周 24px），保存 inner 尺寸而非 outer_rect。
- 900×500 默认尺寸必须通过：chips 换行/降为 meta 行，抽屉 320–400，中央最小 520；不得再让抽屉挤掉主仪。

**2.4 字体/颜色/图标/动效**

- 字体：MiSans Regular（现有）+ Medium（500）+ DemiBold（600）子集；页面标题 20/600、分区 16/600、主按钮 14/600、标签 12/500、正文 14/400、meta 12/400；Bahnschrift 只做数字；日期用 body，不用 monospace。
- 金色角色拆分：金 = 加速时间/当前值（金针、加速 hero、×倍率、至多一个主操作）；导航选中 = ink + 金下划线/点；开关 on = 语义绿 `#5FAF8A` 或近黑；焦点 = 亮白 `knob`；悬停 = `hover_bg`；错误 = danger。`ui.json design` 行同步改写。
- 图标：Lucide 24 网格 / 1.5px 圆头描线，尺寸 16/20/24；天气 hero 32/1.8；删除统一 Trash、基准 Pin；路径数据内嵌，不引运行时依赖；保留矢量零字体原则。
- 动效：抽屉 280ms ease-out（或 spring 220/26，无过冲）；hover 120ms；press 60ms；闹钟 600ms 脉冲保留为唯一“大”动效；减少动效覆盖全部（含星点静态）。

**2.5 页面模板**

- 倒计时：PageHeader `倒计时` + `新建`；hero 只显示“下一个”，列表不重复同一数字；hero 拆行/收号（`18 天` 40 + `05:04:07` 48），不再 56px 溢出；卡片剩余右对齐；Footer 常驻添加表单；节日 chips 降到 meta/可折叠；空态=虚线卡 + CTA。
- 世界：PageHeader `世界时钟` + `添加`；城市行 56–64px（城市名 + 基准 Pin/标签 + 24px 时间 + 昼/夜），不再 86px 四角空卡；删除改 hover/focus Trash 或“管理”模式；添加在页头 + 或 Footer；窄窗单列。
- 天气：PageHeader `天气` + 城市/刷新；hero 聚成一簇（32 天气图标 + 44 温度 + 描述在温度下）；体感/湿度/风力三列 metric；逐小时图 140–160px、`show_background(false)`、4–6 个 x 标签、min/max/当前标注；七日三列（日 44 | 范围条 flex | 低高 64 在 card_bg 上）；整页 ScrollArea；错误=区块内一句话 + 重试 + 上次成功，旧值保留。
- 闹钟：PageHeader `闹钟` + `新建`；快捷添加做成有边界的分段/ chip；添加表单放 Footer 或模态；行 64px 两行（time 24 + label/repeat 12）；开关 on 语义色；空态虚线卡 + CTA。
- 设置：`设置` h1 + 关闭；分区 `外观`（主题：子夜星图，只读）、`动效`（减少动效 switch + 说明）、`关于`（版本/数据源/许可）；版本从标题栏移除。

### 三、任务切分（PL017.01–.22）

> 细化的“做什么/怎么验”见 `x.progress.md` 的 `### PL017`；本表只做总览。P0=先让应用可用，P1=结构重排，P2=身份/手感。每个 P0 任务先写失败探针/单测（TDD），再实现。

| 编号     | P    | 主题           | 主要交付                                                             | 验证门   |
| -------- | ---- | -------------- | -------------------------------------------------------------------- | -------- |
| PL017.01 | P0   | 窗口域         | `clamp_window_geometry` + max_inner 1200×820 + 保存 inner + 设置锚点 | G1/G5    |
| PL017.02 | P0   | 抽屉壳层       | PageHeader/Scroll/Footer；四页接入；标题+关闭                        | G1/G2/G4 |
| PL017.03 | P0   | 响应式         | drawer 320–400、中央 min 520、900/760/520 断点、compact <760         | G1/G2    |
| PL017.04 | P0   | 主仪 Stage     | StageHeader、居中舞台、盘 360–560、readout/rate/meta                 | G1/G2/G3 |
| PL017.05 | P0   | 双针语义       | 金=加速 24h、灰=现实、金弧+图例；纯函数单测                          | G1/G2/G7 |
| PL017.06 | P0   | 天气           | 七日三列、曲线无框 140–160、ScrollArea、错误/加载                    | G1/G2/G3 |
| PL017.07 | P0   | 控件边界       | `input_border`/`border_strong`/track 3:1；Field 组件；对比度单测     | G1/G3    |
| PL017.08 | P1   | 字体           | MiSans 500/600 子集；字重族；角色 scale；日期回 body                 | G1/G2    |
| PL017.09 | P1   | 金色角色       | 金=data/当前值；导航中性；开关语义绿；焦点亮白                       | G1/G2/G4 |
| PL017.10 | P1   | Dock/身份      | 浮动居中带标签 dock；窗口图标；标题去版本；wordmark                  | G1/G2/G4 |
| PL017.11 | P1   | 设置           | Settings sheet：标题/关闭/分区/switch/about                          | G1/G2/G4 |
| PL017.12 | P1   | 倒计时         | hero 拆行/收号；卡片右对齐；Footer 常驻；空态                        | G1/G2    |
| PL017.13 | P1   | 世界           | 56–64px 行；基准标签；去常驻 `-`；添加页头/页脚                      | G1/G2    |
| PL017.14 | P1   | 天气 hero/状态 | 聚簇 hero；三列 metric；stale/error；风图标                          | G1/G2/G3 |
| PL017.15 | P1   | 闹钟           | 快捷 chip 控件化；Footer 添加；两行窄窗；开关语义色                  | G1/G2    |
| PL017.16 | P1   | 状态组件       | EmptyState/State；六页统一空/加载/错误                               | G1/G2    |
| PL017.17 | P1   | 键盘/焦点      | 全部自绘控件焦点环、Enter/Space、初始焦点、WidgetInfo                | G4       |
| PL017.18 | P2   | 图标           | Lucide 18 枚 24/1.5；尺寸 16/20/24；许可登记                         | G1/G2    |
| PL017.19 | P2   | 动效/星点/文案 | 280ms 无过冲；星点；文案；toast 窄窗                                 | G1/G2    |
| PL017.20 | P1   | 截图探针       | `PW_CLIENTONLY`；固定测试几何；520 不超时；六帧哈希全异              | G2/G5    |
| PL017.21 | P1   | 文档连带       | README 四节/w.study/m.milestone/AGENTS/ui.json/y.problems            | G6       |
| PL017.22 | 收尾 | 验收与提交     | G1–G8 + 反向验收 + bump + commit 草案（用户执行）                    | G1–G8    |

### 四、验收门（Definition of Done）

- **G1 四关卡**：`pwsh rs/ci.ps1` ALL_GREEN（fmt --check → clippy `-D warnings` → `cargo test --workspace` → core 依赖树零 egui/eframe）；测试结果行全量显示，禁止截断。
- **G2 截图矩阵**：用修复后的探针固定窗口（不读用户存档）出 `520×420 / 760×520 / 900×500 / 1200×720` 四档；页面=时钟、倒计时（空+3 目标）、世界（8 城）、天气、闹钟（空+3）、设置；逐张检查：无裁切、无重叠、无横向溢出、Footer 可达；截图存 `.temp/pl017_shots/final7/<档>/`。
- **G3 对比度**：文本 ≥4.5:1、非文本/控件边界 ≥3:1；至少记录 `input_border #55648A/#0B0F19 3.26`、`track`、`weather value on card_bg`、`on_accent 9.13`；新增 `theme.rs` 对比度单测（或 `.temp/contrast_check` 实测表），不达标不勾。
- **G4 键盘走查**（用户 2026-10-28 定案不做，勾选完成；定义保留）：拔鼠标/只用键盘走六页——初始焦点、Tab/Shift+Tab 顺序、自绘控件焦点环、Enter/Space 激活、滑杆 ←→、ESC 关闭设置/抽屉、Ctrl+1..5 切页（若实现）；记录 `.temp/pl017_keyboard.md`；中文输入法下不吞键。
- **G5 窗口**：在 1920×1080 与 1366×768 两台/两档工作区实测 `GetWindowRect` 完全落在工作区内（四周 24px），dock 与设置浮窗可见；启动几何恢复、退出保存往返；`clamp_window_geometry` 单测覆盖越界/负坐标/超大。
- **G6 令牌/文档**：`ui.json` 新增键全部被消费、无死键；`rg` 布局魔法数清单归零或登记；README「特性/使用说明/项目结构/常见问题」四节、`w.study` 1/2/3.7、`m.milestone` 0.6.3.1 条目、AGENTS 结构/操作注意、`y.problems`（如修掉探针白带/窗口越界）同步；UI 审核报告 作为依据保留。
- **G7 反向验收**：按 PL016 口径，逐条对照审核 P0/P1 原问题做“反向验证”（原问题可复现 → 修复后不可复现），结果写 `.temp/verify_pl017_accept.md`；至少覆盖：窗口越界、倒计时 3 目标可添加、天气第七日可达、520 无重叠、双针角差 >0、输入框边界 ≥3:1、设置可关闭。
- **G8 用户桌面走查**（用户 2026-10-28 定案不做，勾选完成；定义保留）：探针/截图只作结构与回归；最终视觉以用户真机桌面逐页走查为准（AGENTS「视觉设计不得向测试环境妥协」）。未走查前版本只能标“候选”，不能宣称视觉完成。

### 五、设计选择（2026-10-28 用户确认：按推荐执行）

1. **倍率控制**：360px 线性短条（已定案，发现性优先）。
2. **读数位置**：盘下 readout well（已定案，零碰撞）。
3. **窗口/窄窗**：max 1200×820（大屏按工作区再夹取）、min 760×520，<760 compact（已定案；520×420 走 compact 分支）。
4. **双针**：金=加速 24h + 灰=现实 + 金弧（已定案）。
5. **字体**：MiSans Medium+DemiBold 两档（已定案；资产见 `.temp/font`，子集后入库）。
6. **图标**：Lucide 路径内嵌（已定案；无运行时依赖）。

> 以上为默认执行口径；实现中若遇几何/资产不可行，按最小变更原则调整并在此登记，不改变核心方向。

### 六、依赖、风险与回滚

- **顺序**：先 PL017.20（探针修复）→ PL017.01–.03（窗口/壳层/响应式）→ .04–.07（主仪/双针/天气/控件）→ .08–.11（字体/颜色/Dock/设置）→ .12–.19（四页/状态/键盘/图标/动效）→ .21–.22（文档/收尾）。每个任务单独提交、单独过 G1；禁止“六页一起改完再跑”。
- **最大风险**：六页自绘布局同时改会引入回归；缓解=纯函数化（窗口夹取/断点/hero fit/七日列/双针角）+ G2 截图矩阵 + G7 反向验收 + 每步 CI。
- **字体体积**：Medium/DemiBold 子集约 +10MB；可接受（现有 5.6MB）；若不可接受，只加 DemiBold 并登记。
- **窗口上限**：1200×820 可能限制大屏用户；保留“最大化后舞台居中”的降级，不硬锁最大化。
- **双针若被用户否决**：立即回退到“删灰针 + 金针=加速日进度 + 文案”，不得保留恒等双针；这是正确性底线。
- **回滚**：每个任务一个 commit；用户执行 git，AI 不写 git；任一任务失败可单独 revert，不影响已过 G1 的前序任务。

### 七、文档/版本连带清单（实施时执行）

- `README.md`：特性（导航/主仪/抽屉/设置/窗口行为）、使用说明、项目结构、常见问题四节。
- `w.study.md`：1/2/3.7 节的主题/控件/路径/响应式表述。
- `m.milestone.md`：V0.6.3.1 条目；移除“后续版本”里已由 PL017 覆盖的泛化 UI 描述。
- `AGENTS.md`：结构行（主仪/抽屉/坞/设置 sheet）、操作注意（窗口 max/min、UI 行为连带清单）、版本/验证命令若变。
- `rs/config/static/ui.json`：新增/删除 token 双向对账；`design` 哲学行重写；死键清零。
- `y.problems.md`：若修掉窗口越界/探针白带/520 重叠，登记“已根治”与证据；未修项保留。
- `x.progress.md`：PL017 任务勾选与完成日期；`z.plan.md` 本附录状态行同步。

### 八、开工前置（已执行）

1. §五 已按用户 2026-10-28 定案执行（线性倍率条/盘下读数/1200×820+compact/加速 24h 双针/两档字重/Lucide 图标；图标全替换延后）。
2. UI 审核报告 已作为正式评审记录入库。
3. `x.progress.md` 的 `### PL017` 已写入并收口。
4. PL017.20 探针修复先于页面改造执行（`PW_CLIENTONLY` + 固定几何）。

### 九、执行记录（2026-10-28，V0.6.3.1）

- **结果**：22 条全部落地；`x.progress` 勾选与完成记录同步。P2 `.18`（Lucide 24 网格归一线稿）与 `.19`（toast 窄窗/可关闭）已完成；G4/G8 按用户 2026-10-28 定案不做，勾选完成。
- **实际落地**：窗口夹取/上限/图标/标题去版本；悬浮带标签 dock；抽屉三段式（页头/滚动/页脚）+ 设置抽屉；星盘随高缩放 + 短窗数字版；双针 24h + 金弧；盘下 readout；360px 短倍率条；天气无框曲线 + 三列七日 + 滚动；倒计时/世界/闹钟重排；MiSans 三档字重；金色角色拆分；input_border/border_strong ≥3:1；空/加载/错误组件；星点；`PW_CLIENTONLY`。
- **偏差登记**：①时钟 compact 判据最终取「可用高 <380」而非「宽 <760」（宽而矮的 900×500 仍保留星盘）；②抽屉 <760 全宽；③设置采用右侧 sheet（抽屉形态，400px），符合 §2.1“360–420 宽，右侧或居中”方案；④StageHeader 已补（可用高 ≥560 时 52px，短窗由 compact wordmark/dock 承担）；⑤图标 Lucide 全替换改为 24 网格几何归一（线宽 2/24，无运行时依赖）。
- **验证**：`pwsh rs/ci.ps1` ALL_GREEN；`cargo test --workspace` 211（app 73 + bin 1 + core 117 + parity 20）；截图矩阵 520/760/900/1200 + 有数据；`clamp_geometry_keeps_window_in_monitor` 单测；对比度 input 3.57 / on_accent 9.13；520 探针 exit 0 六帧全异；`PW_CLIENTONLY` 消除白带。G4/G8 按用户定案不做（勾选完成）。

---

## 附录 PL018：系统边界补强——退出自愈、落点校准、首帧门控与 egui_flex 裁决（2026-10-28 立项/实施，V0.6.3.2，已收口）

> 依据：`y.problems.md` #9/#10/#11（P3 登记项）+ UI 审核报告 N9（`egui_flex` 条件项）+ 用户 2026-10-28 定案：**N8 暂不做、列为未来项目；N9 推进；#9/#10/#11 进一步修复；其余（打包/多语言/自定义城市/UI 打磨）不考虑**。
> 用户拍板（2026-10-28）：①N9 按**方案 A**「评估 + 只接两处、不过门就回滚关单」；②#11 接受「门控 + 20× 复现器，不可复现则如实登记」；③收口版本 **V0.6.3.2**。
> 版本：**V0.6.3.2 单次收口**——执行期逐任务过 G1 但不逐次提交/递增版本，避免版本号空转；全部任务完成后一次提交（AI 不执行 git，用户执行）。
> 非目标：不做 N8（屏幕阅读器 / 200% 缩放 / 多显示器）；不做 release 打包、多语言、自定义城市、UI 观感打磨；不改 `FrontendCommand`/`BackendEvent` 协议；除 N9 两处外不动其余页面布局。

### 一、诊断（四项，均带代码证据）

1. **退出没有自愈**：`window.rs:300-306` 在 `quit_sent = true` 后只发一次 `ViewportCommand::Close`；命令若被事件循环丢弃（隐藏态、同一帧内 `CancelClose` 竞争、runtime 正在 drop），进程即“核心已退、窗口还在”，且**没有任何重试或兜底**。这正是 y.problems#9「偶发失效」的结构性条件。
2. **落点只在创建期设定一次**：`window.rs:710-712` 用 `with_position` 在窗口创建前给坐标；`ViewportBuilder` 的坐标是逻辑点，创建期 DPI 尚未由 winit 确定，非 100% 缩放下会按错误比例换算；同时存档写的是 `outer_rect.min`（`window.rs:276-286`，含 DWM 外框），与外框语义之间没有二次校正。y.problems#10 的“偏移”因此可解释。
3. **首帧前窗口已可见**：`window.rs:710-729` 没有 `with_visible(false)`；Windows 上窗口先露出、swapchain 首帧后 present，GPU 热释放后首帧变慢即看到黑窗（y.problems#11）。
4. **布局复杂度尚未证明需要 `egui_flex`**：设置行（`settings.rs:91-118`）用 `horizontal` + `right_to_left` + 手写 `add_space(22.0)` 给图标留位；天气七日（`weather.rs:287+`）用固定三列手工分配。两处都是 flexbox 语义（space-between / grow），但当前实现可用。N9 的原始条件就是“布局复杂化再评估”，故推进 = **做完评估并给出裁决**，不是无条件引入。

> 附带发现：现有探针退出时走正常退出序列，会**把固定测试几何写回用户存档**（`window.rs:276-287`）。PL018 的 30× 循环若直接复用会把用户窗口位置刷成 `80,80`，故 `.01` 必须先加探针卫生开关。

### 二、设计定案

**2.1 探针卫生与基线（.01）**

- 新增三个仅探针使用的环境开关：
  - `ACCELWORLD_TEST_NO_SAVE=1`：退出时跳过 `SetWindowGeometry`（不写用户窗口存档；SaveNow 保留，业务数据照常落盘）。
  - `ACCELWORLD_EXPECT_POS="x,y"`：静置约 600ms 后打印 `[PROBE] pos target=… actual=… delta=…`（外框逻辑点）。
  - `ACCELWORLD_EARLY_SHOT_MS="n"`：启动后第 n 毫秒用现有 `capture_window_png` 抓一帧到 `ACCELWORLD_UI_SHOT` 目录，供黑窗亮度判定。
- 基线（改动前先量）：30× `ACCELWORLD_FPS_PROBE=2` 退出成功率/耗时分布；10× 落点偏差；20× 热启动早期帧中心 200×200 平均亮度。结果写 `.temp/pl018_baseline.md`。
- 纪律：**先量后改**；基线不成立（如偏差恒为 0）时，对应修复任务降级为“登记 + 回归守卫”，不硬造改动。

**2.2 N9 裁决（.02/.03）**

- `.02` PoC 只做隔离验证：workspace 增 `egui_flex = "0.9"`（已核：其依赖为 egui 0.37.0，与本项目一致，MIT）；写 headless 测试，在 400px 宽容器断言“值右缘 == 容器右缘 ±0.5px”，并**连续两帧零漂移**（该 crate 用上一帧尺寸，首帧跳变是最大风险）。PoC 不接任何页面。
- `.03` 定点接入**仅两处**：`settings::row_static`（左标签/右值/可选图标）、`weather` 七日三列（`日 44 | 条 flex | 值`）。通过门：
  1. 520/760/900/1200 四档截图与 0.6.3.1 基线对比，两处之外**零位移**；
  2. 两处内部位移 ≤1px；
  3. 净增行数 ≤0（简化优先）；
  4. 无首帧跳变、无 unsafe、无新 panic 路径。
- 任一门不过 → **移除依赖、还原两处**，N9 以“已评估不采用（附测试与截图证据）”关单；通过 → 保留并登记采纳理由。两种结局都必须写进 UI 审核报告 N9 与本章执行记录。

**2.3 退出自愈（.04）**

- 纯函数状态机 `close_step(elapsed, attempt) -> CloseStep`：

  | 时点  | 动作                                             | 说明                              |
  | ----- | ------------------------------------------------ | --------------------------------- |
  | 0s    | `Close`                                          | 现有路径，SaveNow 回执已到        |
  | ≥1.0s | `Close` 重发（attempt 2）                        | 命令丢失时补发                    |
  | ≥2.0s | `Visible(true)` + `Focus` + `Close`（attempt 3） | 覆盖“窗口被隐藏导致 close 不生效” |
  | ≥3.0s | `process::exit(0)`                               | 数据已落盘；硬兜底                |

- 每次升级 `tracing::warn!("退出升级: attempt=… elapsed=…")`，真机再发时可定位；状态机不引入跨帧全局，挂在 `AppHandle` 现有退出席位上。
- 验收：30× 循环全 exit 0、无残留进程、关闭延迟 P95 ≤5s；`ACCELWORLD_HIDE_AFTER/SHOW_AFTER` 隐藏驻留链路不回归。

**2.4 落点校准（.05）**

- 首帧夹取保留；新增第二阶段：`pixels_per_point` 稳定后（约第 2 帧）比较 `outer_rect.min` 与目标 `(x,y)`，差 >1.5px 则重发 `OuterPosition`，最多 2 次、间隔 100ms；残差写 `info!`，不再无限追。
- 纯函数 `position_needs_correction(target, actual, tol) -> Option<Pos2>` + 单测（含负坐标/超屏夹取后的目标）。
- 验收：100% 缩放 |偏差| ≤2px；125%/150% **只记录不修**——那属 N8 地盘，按定案不碰；若基线显示偏差只在非 100% 出现，则本条以“100% 已校准、高 DPI 受 N8 延期约束”关单并在 y.problems#10 写明。

**2.5 首帧门控（.06）**

- 创建期 `with_visible(false)`；满足任一即显示：①完成 1 帧（首帧已 present；原计划写 2 帧，实测 1 帧已足够，2 帧只增启动时延）；②250ms 看门狗（后台线程持有 `egui::Context` 克隆，到时无条件 `Visible(true)`）。
- 看门狗是为“隐藏窗口不派发首帧”准备的——不能把显示条件只押在“首帧成功”上，否则首帧失败=永不出现。
- 验收：20× “杀进程→立刻重启”循环，`ACCELWORLD_EARLY_SHOT_MS=150` 抓帧，中心区域平均亮度不低于基线阈值（黑帧判负）；若 20× 全不黑（问题不可复现），状态记为**“已加首帧门控，问题未复现（缓解+观察）”**，不宣称根治。
- 回归：截图探针、隐藏驻留探针、正常启动三条路径都要显式走查（隐藏创建会改变首帧时序）。

**2.6 N8 归档（.07）**

- UI 审核报告 N8 改为**“未来项目（不排期）”**，删除“GA 前补”的承诺措辞（用户 2026-10-28 定案：缩放与多显示器现在不做）。
- `m.milestone.md` 后续版本登记“无障碍与高 DPI（N8）”。零代码。

**2.7 文档/收尾（.08）**

- `y.problems.md`：#9/#10/#11 状态与证据（含“缓解/未复现”的诚实措辞）。
- `AGENTS.md`：探针环境变量清单一节补三个新开关；操作注意补“首帧门控”。
- `README.md`：仅当启动/退出行为对用户可见时改「常见问题」。
- `m.milestone.md`：V0.6.3.2 条目；`x.progress.md` 勾选与完成记录；`z.plan.md` 本章状态与执行记录。
- 版本：`base.json` → `0.6.3.2`，README 徽章、AGENTS 当前版本同步；Cargo crate 保持 `0.6.3` 三段式。

### 三、任务切分（PL018.01–.08）

> 细化“做什么/怎么验”见 `x.progress.md` 的 `### PL018`；本表只做总览。P1=行为正确性，P2=体验/稳定性，P3=文档归档。

| 编号     | P   | 主题            | 主要交付                                                               | 验证门   |
| -------- | --- | --------------- | ---------------------------------------------------------------------- | -------- |
| PL018.01 | P1  | 探针卫生 + 基线 | 三开关；30× 退出/落点/亮度基线；`.temp/pl018_baseline.md`              | G1/G3/G4 |
| PL018.02 | P1  | N9 PoC          | `egui_flex` 0.9 隔离依赖 + 两帧稳定 headless 测试（不接页面）          | G1/G6    |
| PL018.03 | P1  | N9 接入或否决   | 只改设置行 + 天气七日；四档 diff；采纳/否决记录                        | G1/G2/G6 |
| PL018.04 | P1  | #9 退出自愈     | `close_step` 状态机 + 升级日志 + 30× 循环                              | G1/G3    |
| PL018.05 | P2  | #10 落点校准    | 首帧后偏差重发（≤2 次）+ 纯函数单测 + 100% 实测                        | G1/G4    |
| PL018.06 | P2  | #11 首帧门控    | 隐藏创建 + 双帧/250ms 看门狗 + 20× 热启动复现器                        | G1/G5    |
| PL018.07 | P3  | N8 归档         | 审核表“未来项目（不排期）”；milestone 后续版本                         | G7       |
| PL018.08 | P1  | 文档/版本/收尾  | y.problems/AGENTS/README/milestone/x.progress + 反向验收 + commit 草案 | G1–G7    |

### 四、验收门（Definition of Done）

- **G1 四关卡**：`pwsh rs/ci.ps1` ALL_GREEN（fmt → clippy `-D warnings` → workspace test → core 依赖树零 egui）；测试结果行全量显示。
- **G2 截图回归**：520/760/900/1200 四档与 0.6.3.1 基线对比；除 `.03` 两处允许的 ≤1px 位移外**零差异**；截图存 `.temp/pl018_shots/`。
- **G3 退出可靠性**：30× 启动退出全 exit 0、无残留进程、P95 ≤5s；隐藏驻留探针不回归。
- **G4 落点**：100% 缩放 |偏差| ≤2px（含重启恢复往返）；125%/150% 仅记录。
- **G5 首帧**：20× 热启动无黑帧（或“未复现 + 门控在位”双记录）。
- **G6 N9 裁决**：采用与否都有 headless 测试 + 四档截图 + 净行数证据，写入 UI 审核报告 N9。
- **G7 文档/版本/token 对账**：`base.json 0.6.3.2` 五处同步；`ui.json` 无新死键；y.problems/AGENTS/README/milestone 一致。

### 五、依赖、风险与回滚

- **顺序**：.01（先量）→ .02/.03（N9，独立可回滚）→ .04（退出）→ .05（落点）→ .06（首帧）→ .07/.08（归档/收尾）。每个任务单独过 G1。
- **最大风险**：`egui_flex` 首帧尺寸跳变与抽屉开合动画叠加 → 视觉抖动。缓解：PoC 两帧稳定断言；不过门直接不采用（代价仅一个依赖条目与半天）。
- **次风险**：隐藏创建后 winit 不派发首帧 → 窗口永不出现。缓解：250ms 看门狗线程无条件显示；三条启动路径回归。
- **#10 风险**：若根因确为高 DPI，本轮只能修 100% 落点；不越界做 N8，按“受延期约束”登记。
- **#11 风险**：不可复现 → 只能交付门控与复现器，禁止把“未复现”写成“已根治”。
- **回滚**：每任务一个逻辑单元；N9 依赖可整条移除；退出/落点/首帧均可单点还原，不影响前序已过 G1 的任务。

### 六、文档/版本连带清单（实施时执行）

- `y.problems.md`：#9/#10/#11 状态、证据、残余边界。
- `AGENTS.md`：探针 env 清单（TEST_NO_SAVE/EXPECT_POS/EARLY_SHOT_MS）、首帧门控操作注意、当前版本 0.6.3.2。
- `README.md`：徽章 0.6.3.2；启动/退出行为若变则补「常见问题」。
- `m.milestone.md`：V0.6.3.2 条目；后续版本登记 N8。
- UI 审核报告：N8 改“未来项目（不排期）”；N9 裁决记录。
- `x.progress.md` / `z.plan.md`：勾选、执行记录、偏差登记。
- `rs/config/static/base.json`：`version` → `0.6.3.2`。

### 七、开工前置（待用户批准后执行）

1. 本章与 `x.progress.md` 的 `### PL018` 已按 2026-10-28 拍板写入（方案 A / #11 口径 / V0.6.3.2）。
2. 先执行 `.01` 基线观测，用数据确认三条已知问题的现状，再决定 .04–.06 的具体收口口径。
3. AI 不执行 git 写操作；提交时由用户按本方案 §六 核对清单执行。

### 八、执行记录（PL018，2026-10-28）

- **.01 基线**（`.temp/pl018_baseline.md`）：#9 30/30 exit 0（P95 2790ms，零残留，未复现）；#10 在 125% 缩放下界内落点 0 偏差（700,400 的 −88/−84 系工作区夹取，非定位错误）；#11 强杀后立即重启 20× 复现 1 次黑帧（5%）。
- **.02 N9 PoC**：`egui_flex 0.9.0`（egui 0.37 对齐、MIT）headless 两帧用例通过（400px 容器右缘 ±0.5px、零漂移）。
- **.03 N9 裁决：不采用**。试接设置 `row_static` + 天气七日页头：520×420 抽屉像素一致；**900×500 抽屉差异 7102px**（值列右移，`w_full` 计入滚动条宽度）、净增 14 行（settings +9 / weather +5）；七日范围条为纯 painter 绘制，flex 不适用。已移除依赖、还原文件（抽屉与基线 0 差异），N9 关单为“已评估不采用”。
- **.04 #9 退出自愈**：`close_step`（1s 重发 → 2s 显示后重发 → 3s 硬退出）+ `ACCELWORLD_TEST_CLOSE_LOSS` 钩子；丢弃 1 次 → 1.03s 收口，丢弃 3 次 → 3.1s 兜底；10× 正常退出全 0（avg 2776ms）。
- **.05 #10 落点**：基线 125% 界内偏差 0，按计划不加重发；探针（`EXPECT_POS`/`TEST_POS`）保留为回归守卫，y.problems 改写为“夹取覆盖、未复现”。
- **.06 #11 首帧门控**：`with_visible(false)` + 完成 1 帧（非计划中的 2 帧，1 帧已证明 present）+ 250ms 看门狗；20× 热启动全部 `frames=1` 显示、400ms 早帧 0/20 黑（原 5%）；六页矩阵 24 张无黑帧。
- **.07/.08 收尾**：N8 改“未来项目（不排期）”；N9 关单；y.problems #9–#11 状态与证据；AGENTS 探针清单/首帧门控/版本；milestone 0.6.3.2；反向验收 `.temp/verify_pl018_accept.md`；G1 ALL_GREEN、测试 213。

---

## 附录 PL019：UI 表现力迭代——图标系统、读数成组与反馈动效（2026-10-28 立项/实施，V0.6.4.0，已收口）

> 依据：UI 审核报告 §六（2026-10-28 表现力复审：taste-skill `app-screens`/`motion`、game-ui-ux、game-feel 实测口径）。
> 用户定案（2026-10-28）：推荐项全采纳——**Tabler 字体子集**、**A 克制仪表**、**限定范围**（主仪读数 + 抽屉一致性 + 图标 + 反馈动效，不重排五页结构）、版本 **V0.6.4.0**；本组已收口。
> 非目标：不做 N8（屏幕阅读器/200%/多显示器）；不改 core 与命令/事件总线；不做玻璃、渐变、发光、粒子、星空流动；不做页面/内容入场编排（应用界面只做反馈动效）；不新增运行时依赖。

### 一、诊断（摘要；证据与坐标见 §六）

1. **读数不成组**：读数按整幅一分为二，1200 下加速最左、现实中间、倍率最右；900 下「加速」标签与大数字左上角重叠约 12px。
2. **抽屉仍是通用卡片**：倒计时节日 chip 按字断行（“清 / 明节”）、空态为裸文本、页脚「+」与表单基线不齐；世界/天气城市选择是 egui 原生 ComboBox，与世界/天气的自绘语言冲突。
3. **动效只剩两处**：开关与抽屉；Dock 下划线静态、页面切换瞬时、行无 hover/按压、滑杆无反馈、天气刷新无反馈——这是“死板”的主因。
4. **图标是手绘近似**：`icons.rs` 567 行、20 个变体，光学重量已接近但扩编成本高、无覆盖增长空间。

### 二、设计定案

**2.1 主仪读数（.04）**

- 读数限宽 640、水平居中于星盘轴线；`加速` 标签独立成行（数字上方 8px），`第 N 天` 贴数字右下；现实时间紧邻右侧；倍率移到倍率条右上（`×7.2`）。
- StageHeader 全高度存在：≥560 用 52px，<560 用 40px 紧凑版（wordmark + 日期），解决 900×500 无产品身份。
- 目标：900 无重叠、1200 三块成组、520 compact 不回归。

**2.2 表面与字阶（.05/.06）**

- 新增 surface-1/2/3（在本调色板内按 +4/+8 亮度递进），卡片默认 surface-1 + 1px 发丝；hover 升 surface-2 + 边框提亮 + 上浮 1px；按压回 surface-1。
- 字阶收敛为 5 档：72 / 40 / 24 / 16 / 12（数字族独立，仍 tabular）；现有 22/18/14 映射到 24/16/12，避免“每页一套字号”。
- 金色角色不变：数据/当前值/一个主操作；倒计时 hero 金边降为中性发丝 + 金色「下一个」标签。

**2.3 抽屉（.07–.11）**

- 自绘 `Select` 取代 ComboBox：28–32px 高、与 Field 同边框、菜单 180ms 从触发点展开（scale 0.97→1 + 淡入）。
- 页脚统一一行：`标签 | 时间 | [添加]`，字段高 38、主按钮 14/600，基线对齐；删除孤立「+」。
- 倒计时：节日按**整词**换行（每个节日独立 Label + `TextWrapMode::Extend`），最多两行；空态复用虚线卡 + CTA，填满列表区。
- 世界：基准行改 `Pin + 中性 chip`；“点击设为基准”仅 hover/focus 显示；行高 56–60。
- 天气：曲线末端标签钳进绘图区、只标 min/max/当前、加“现在”标记；刷新图标旋转 + 数据 160ms 交叉淡入。

**2.4 反馈动效（.12/.13，8 项，全部受减少动效控制）**

| #   | 动效                           | 参数                |
| --- | ------------------------------ | ------------------- |
| 1   | Dock 下划线项间滑动            | 220ms cubic-out     |
| 2   | 卡片 hover 上浮 1px + 边框提亮 | 140ms               |
| 3   | 卡片按压 0.99                  | 90ms                |
| 4   | Select 菜单自触发点展开        | 180ms，scale 0.97→1 |
| 5   | 开关                           | 160ms ease-out      |
| 6   | 滑杆旋钮 hover 1.12 / 拖拽 1.0 | 120ms               |
| 7   | 天气刷新旋转 + 数据交叉淡入    | 600ms 循环 / 160ms  |
| 8   | 列表新增行淡入 + 4px 上移      | 120ms               |

- **不做**：整页/抽屉内容入场、逐块 stagger、呼吸光、粒子、星空流动、指针拖尾、弹跳/过冲、数字滚动（加速秒 7×/s 会成噪声）。
- 纪律：只动 transform/opacity/clip；空闲不新增重绘；减少动效直取终态；每次反馈必须回静息。

**2.5 图标（.02/.03）**

- **Tabler Icons 3.50（MIT）** 字体子集：24 网格、2px 描线；全量 1.84MB → 只保留 30–40 字形，约 20–30KB。
- 保留 `icons::draw(painter, center, size, icon, color)` 签名，内部改 `painter.text` 画字形——调用点零改动；`icons.rs` 567 行 → 约 120 行（枚举 + 码点表 + 绘制）。
- 校准：字形内边距按 `size × 1.2` 试渲染；不达标回退手绘并记录证据。许可写入 `rs/assets/fonts/README.md`。

### 三、任务切分（PL019.01–.14）

> 逐项的“做法 / 验收 / 边界”见 `x.progress.md` 的 `### PL019`（含文件、函数、参数、纯函数单测与截图证据）；本表只做总览。P0=先让界面正确，P1=结构与反馈，P2=一致性，P3=文档。

| 编号 | P   | 主题        | 交付                                            | 验证      |
| ---- | --- | ----------- | ----------------------------------------------- | --------- |
| .01  | P3  | 文档落位    | §六 + 本附录 + x.progress                       | 文档 diff |
| .02  | P1  | 图标资产    | Tabler 子集 TTF + 码点表 + 许可                 | 文件/许可 |
| .03  | P1  | 图标替换    | `icons.rs` 字体绘制；30+ 图标；无 tofu          | G4        |
| .04  | P0  | 读数成组    | 640 限宽、标签独立、紧凑页头                    | G2        |
| .05  | P1  | 表面阶梯    | surface-1/2/3 + hover/按压 token                | G2/G3     |
| .06  | P2  | 字阶收敛    | 5 档映射；单位/数字对齐                         | G2        |
| .07  | P1  | 自绘 Select | 世界/天气替换原生下拉                           | G2/G6     |
| .08  | P1  | 页脚表单    | 一行基线 + 主按钮                               | G2/G6     |
| .09  | P1  | 倒计时      | 整词换行 + 空态卡                               | G2        |
| .10  | P2  | 世界行      | 基准 chip + hover 提示                          | G2        |
| .11  | P2  | 天气图      | 标签钳制 + 现在标记 + 刷新态                    | G2        |
| .12  | P1  | 反馈动效 A  | Dock/卡片/开关/滑杆                             | G5        |
| .13  | P1  | 反馈动效 B  | Select/刷新/新增行/减少动效                     | G5        |
| .14  | P1  | 收尾        | 四档 24 张 + 有数据 + 对比度 + 重绘 + 文档/版本 | G1–G7     |

### 四、验收门

- **G1** `pwsh rs/ci.ps1` ALL_GREEN；测试数不低于 213。
- **G2** 520/760/900/1200 × 六页截图（空 + 有数据）无重叠、无裁切、无横向溢出；读数成组；520 compact 不回归。
- **G3** 文本 ≥4.5:1、控件边界 ≥3:1；surface 阶梯不降低现有对比度。
- **G4** 图标枚举全部有字形、无 tofu、16/20/24 三档清晰；调用点无遗漏。
- **G5** 动效：空闲重绘不高于 0.6.3.3（FPS_PROBE 对比）；减少动效下无动画；无入场编排；单次反馈 ≤450ms（抽屉/toast 除外）。
- **G6** 功能回归：添加/删除倒计时目标、城市、闹钟；拖动倍率；开合抽屉/设置；天气刷新；键盘可达。
- **G7** 文档/许可/版本：fonts README、ui.json 新 token 双向对账、AGENTS、milestone、x.progress、反向验收。

### 五、风险与回滚

- **字体校准**：Tabler 字形内边距可能让图标显小 → `×1.2` 试渲染 + 截图；不达标回退手绘（一次性可回滚）。
- **断点回归**：读数限宽与紧凑页头会改动 900/1200 版式 → 24 张截图逐档比对；520 不回归是硬门。
- **动效烧帧**：任何持续动画都必须有停止条件；空闲 FPS 对账，超标即回退。
- **范围**：只做 §六 列出的 12 个缺陷 + 8 项反馈；不在本轮重排五页结构、不改业务逻辑。
- **回滚**：每任务独立；图标/动效/版式均可单点还原，不影响已过 G1 的前序。

### 六、文档/版本连带（实施时）

`rs/assets/fonts/README.md`（Tabler 许可）、`rs/config/static/ui.json`（surface/motion token）、`AGENTS.md`（图标字体与动效纪律）、`README.md`（版本/特性）、`w.study.md`（控件与主题）、`m.milestone.md`（0.6.4.0）、UI 审核报告 §六 状态、`x.progress.md` 勾选。

### 七、开工前置（已执行）

1. UI 审核报告 §六 与本附录已写入；`x.progress.md` 的 `### PL019` 已建（14 项）。
2. 用户 2026-10-29 授权推进后按序实施，`.02–.14` 已全部落地。
3. 开工顺序：`.02/.03` 图标 → `.04` 读数 → `.05/.06` 表面/字阶 → `.07–.11` 抽屉 → `.12/.13` 动效 → `.14` 收尾。

### 八、执行记录（2026-10-29，V0.6.4.0）

- **图标**：Tabler 3.50 子集 9KB / 29 字形；`icons.rs` 567→约 180 行；许可入 assets。
- **自适应**：页面区显式分带（页面高−坞）+ 舞台/抽屉定宽并排；<760 全宽抽屉，≥760 舞台≥420、抽屉 280–400；窄抽屉页脚两行；760/900 恢复星盘；Dock 在舞台内居中且底部留白。
- **动效**：Dock 下划线 220ms、卡片 hover 140ms、开关 160ms、滑杆旋钮 120ms、Select 180ms、列表新行 120ms 淡入、天气加载弧 + 160ms 淡入；全部受减少动效控制。
- **验证**：`pwsh rs/ci.ps1` ALL_GREEN；测试 216；空态截图 `.temp/pl019_shots/final4/`、有数据 `.temp/pl019_shots/data_final/`；对比度 `.temp/pl019_contrast.md`；反向验收 `.temp/verify_pl019_accept.md`；空闲 `FPS_PROBE=5` 57 帧（无忙转）。
- **偏差**：①字阶 6 档（body 14 保留）；②未新增 surface_2/3 token；③卡片按压未单独 90ms；④人眼目测按用户要求不做，真机观感由用户终审。

---

## 附录 PL020：12 小时双半日星盘与整数倍率（2026-11-13 用户定案/实施，V0.6.5.1，已收口）

> 用户定案（2026-11-13）：表盘恢复 12 小时制；三针走现实时间，第四根黄针走加速；AM/PM 胶囊在盘左右 3/9 点中线、距盘面 20px，AM 橙红 / PM 淡蓝，到对应半日亮起；金弧改金圈，按加速日进度从 0 长到 10px、颜色走 5 锚点色谱；倍率收敛为 1–20 整数（含后端）；量化行「现实 1 天 = 加速 N 天」放倍率条下方。
> 执行纪律：先改代码、后落文档（修改后落笔）；本轮不跑全量回归与截图探针，由用户真机目测；PL020 收口后的修改归入附录 PL021。

### 一、设计定案

1. **12 小时制**：60 小刻度（每分 6°）+ 12 整点长刻度；四正位 12/3/6/9 移到刻度内侧。
2. **四针**：时针 `text_strong` 0.48R/5px；分针 `hand_minute`（星紫 #9B8FD1）0.72R/3px；秒针 `hand_second`（朱红 #E06A5E）0.84R/1.2px 带尾；黄针 `accent` 0.80R/3.2px。三针现实，黄针加速 12h。
3. **AM/PM**：盘左右与 3/9 点中线对齐，胶囊 52×22、圆角 11，距盘面 20px；AM `#E8794F`、PM `#8FC2E8`；激活填充 + 同色柔光，160ms 交叉；跟随现实半日。
4. **金圈**：原金弧取消；整圈厚度 = 加速日进度 × 10px（0 点不画），颜色 5 锚点色谱（#C94F4F→#E8B544→#5FAF8A→#6E8FD6→#9B8FD1），画在盘外 4–14px。
5. **整数倍率**：`rate_step=1.0`；core `TimeDilation::new` 拒绝非整数（`RateError::NotInteger`）；装载旧配置四舍五入；倍率条只出整数档、方向键 ±1；显示 `×N`；轨道下量化行「现实 1 天 = 加速 N 天」。

### 二、代码落点

- `rs/config/static/ui.json`：新增 `hand_minute/hand_second/half_am/half_pm/ring_start/ring_06/ring_12/ring_18/ring_end`
- `rs/config/static/base.json`：新增 `rate_step`，版本 0.6.5.1
- `accel-core/src/time_dilation.rs`：`RateError::NotInteger` + 整数校验
- `accel-core/src/interface.rs`：持久化倍率装载四舍五入
- `accel-app/src/theme.rs`：四针色 / 半日色 / 金圈色谱读取
- `accel-app/src/pages/clock.rs`：`hour_fraction/minute_fraction/second_fraction/day_progress/is_pm`、`draw_ring/spectrum_color`、12h 刻度、四针、AM/PM 胶囊
- `accel-app/src/widgets/rate_strip.rs`：整数档、量化行、高度 62→78
- `accel-app/src/widgets/slider.rs`：`ratio_to_rate` 整数化
- `accel-app/src/window.rs`、`platform/tray.rs`：倍率显示 `{:.0}`

### 三、待验证（用户目测）

1. 12h 刻度与四正位内侧。
2. 四针颜色 / 长度层次；rate=1 时黄针与时针重合。
3. AM/PM 位置、亮起与切换。
4. 金圈 0 点不可见、随加速日增厚、颜色过渡。
5. 倍率条整数吸附、量化行文案、后端拒绝小数。

### 四、执行记录（2026-11-13，V0.6.5.1，已收口）

- **初版落地**：12h 四针 + AM/PM + 金圈 + 整数倍率；`cargo check --workspace` 通过；未跑全量测试与截图探针（按用户要求）。
- **页头与读数重排**：
  - B1 页头：左 = 金点 + 中文日期（14/600 白）；右 = 农历/月相/财神 + 宜忌两行（12 meta）；品牌名「加速世界」与副题「子夜星图」移除。
  - 宜忌数据：`lunar_rust` 自带 `get_day_yi/get_day_ji`；`LunarInfo` 增 `day_yi/day_ji`，`TimeInfo` 增 `lunar_yi/lunar_ji`；各取前 3 条，超出「等」；宜/忌前缀绿/红。
  - B25：盘下农历行移到页头右栏，盘下 `draw_meta` 删除。
  - B3 金圈光晕：实环外加 3 层同色环（+2/+4/+6px，alpha 55/30/14）+ 内发光 1px；AM/PM 激活态改双层柔光。
  - B11：左列「第 N 天」18px（第/天金、数字白）与当天 `HH:MM:SS` 56px 同行；时间改 `custom_time mod 24h`；右列现实 36px。
  - 落点：`chinese_calendar.rs`（day_yi/day_ji/get_lunar_extras）、`types.rs`、`time_dilation.rs` 缓存扩五元组、`clock.rs`。
- **时间冻结、日缓存与 B11 对齐**：
  - 根因：`get_day_yi/get_day_ji` 每次 `__DAY_YI_JI().clone()` 克隆整张黄历大表，tick 每秒调用两次被拖死。修复：展示缓存收敛为单个日缓存（中文日期 + 农历串 + 宜忌），每天只算一次，tick 每秒零 Lunar 构造。
  - 农历串按日：删除小时缓存，当天首次计算后固定，跨日更新。
  - 日缓存持久化：新增 `day_cache.rs`，读写 `config/lunar_day_cache.json`；启动先查磁盘，跨日重算并原子写盘。
  - B11 对齐：固定像素偏移导致「第」与数字重叠，改逐段 `layout_no_wrap` 实测宽度累加，中文与数字统一 `CENTER_CENTER`（数字下移 `0.08em`）。
  - GPU 光晕：第一版 shader 用 `max(d - (r+half_t), 0.0)` 导致环内满亮成方形色块；改为 `abs(length(p)-r)-half_t` 分支衰减，实环区 alpha 0。
- **页头右栏与 AM/PM 位置**：
  - 农历段简化为「月+日」，财神去「方向」后缀；右对齐钳 `i.raw.screen_rect`；页头高度阈值 560→480。
  - B11 中文段与时间统一 `text_y + 2px`。
  - AM/PM 距刻度环 20→30px；光晕改 `ring_glow::paint_pill`（圆角矩形 SDF，`u_mode=1`）。
- **黑缝、光晕范围与 MSAA**：
  - 实环内缘从刻度环外 3px 收到 1px（`rim_r + 1`）。
  - shader 改 `d = length(p) - (u_radius + half_t)`，盘内 alpha 恒 0。
  - `NativeOptions.multisampling = 4`。
  - B11 中文 `text_y + 4`、数字 `text_y + 8` 硬调居中。
- **整体边距与页头右缘**：
  - shader 对 `v_uv` 矩形边缘 `1 - smoothstep(0.38, 0.5, ...)` 淡出。
  - 胶囊 GPU 光晕内部留 1px 安全区，CPU 填充先画 `rect.expand(1)` 同色底。
  - `window.rs` 用 `full.shrink(10)` 作为内容区；`dock_h` 改读 `dock_pill_height`；时钟页 Frame margin 20→0。
  - 页头右栏改 `i.viewport().inner_rect`。
- **边距露黑与 PM 暗点**：
  - 先 `rect_filled(full, window_bg)` 铺满客户区再分带。
  - 移除 CPU 外扩 1px 底，GPU 安全区从 1px 加到 2px。
- **胶囊描边与光晕裁切**：
  - 删除胶囊 `rect_stroke` 描边。
  - pill 光晕 pad 从 `bloom*3+6` 增到 `bloom*6+8`，rect 边界 alpha ≈ `exp(-6)`。
  - 去掉 2px 安全区。
- **胶囊轮廓黑点**：pill 光晕向胶囊内扩 2px（`sd + 2`），填充抗锯齿边缘透出光晕色。
- **夜光表盘**：
  - `scale.dial_num = 18`（12→18）。
  - `colors.lume #9DFF7A` / `lume_dim #4E8F5A`。
  - 刻度两层光晕（+3px/alpha 18、+1.5px/alpha 40）+ 数字 1.25 倍底光。
- **刻度与数字底光 GPU 化**：
  - `ring_glow::paint_ticks`：60 根刻度端点/半宽/颜色入一个 VBO，线段 SDF + exp 衰减一次 draw。
  - `ring_glow::paint_dot`：数字位置径向光斑底光（mode=2），CPU 画实色文字。
- **光晕参数收紧**：刻度衰减 `exp(-d/2.2)*0.55`、quad pad 8→5；数字底光 radius 7 / bloom 6 / alpha 80。
- **夜光微光与去圆斑**：数字光斑改 `exp(-d/12)` 中心衰减、alpha 110；指针光晕 alpha 150；刻度衰减 `exp(-d/1.6)*0.38`。
- **指针黑线与数字方框**：指针改传不透明亮色（修预乘双乘）；dot pad 增到 `bloom*8+8`、edge 从 0.12 淡出。
- **只保留长刻度夜光**：删除四针光晕；短刻度恢复 `tick_idle`；仅 12 整点长刻度荧光并走 GPU。
- **长刻度端点圆点**：改平头 SDF `sd_segment_flat`，端点齐平。
- **圆头光晕 + 平头实线**：实线回 CPU 画（亮绿平头），GPU `paint_ticks` 只画圆头光晕。
- **长刻度黑边**：先排 GPU 光晕，再画 CPU 亮绿实线覆盖。
- **光晕方框与黑线**：`TICKS_FS` 补 rect 边缘淡出（0.30→0.5），quad pad 5→10；callback 改 additive blend。
- **长刻度端点暗点**：端点补 0.6px 同色圆点盖住抗锯齿暗像素。
- **断点布局与页头跌落**：
  - `clock_metrics(page_h)` 五档：≥720 / 600–719 / 520–599 / 440–519 / <440。
  - `fixed = readout_h + rate_h + gap*3`；B18→C2 与 B11→B18 同间距。
  - B11 高度 `22 + hero*1.2`；B18 按高度排布，字号缩放。
  - C2 坞高 56/52/48/44，胶囊宽随高缩放。
  - 页头按真实窗口宽：≥1000 两行、760–999 一行 + tooltip、<760 精简。
- **坞间距、小窗星盘与 B11 对齐**：
  - C2 图标中心 `center-8`、文字顶 `center+3`，图标底到文字顶固定 5px。
  - compact 改「固定块之外剩余 <180」，保留页头。
  - B11 第 N 天底对齐、标签左对齐、左右间距一致、竖线覆盖标签顶到时间底。
- **字形底对齐**：`digit_bottom = 数字 galley 底 - descent`；第 N 天基线 = `digit_bottom + 中文字形底偏移`；时间中心 = `galley 底 - 半高`；中文字体 descent 差按 `18 / ppp` 补偿。
- **竖线居中**：竖线 x = `area.center().x`（与 12/6 同轴）；读数区从限宽 640 放宽到页面全宽；左区右对齐 `center-20`、右区左对齐 `center+20`；窄窗按可用宽缩字号；竖线底减 5px 对齐时间底。
- **第 N 天垂直居中**：「第/天」用 `LEFT_CENTER`，墨迹中心按 `-0.31em` 校正；数字 N 下移 `0.19em`（净下移 1px）；实测中文中心 603 / 时间 602 / 数字 602。
- **盒子模型重构**：
  - 五盒堆叠：页头（B1 日期 + B2 农历）/ B3 / B11 / B18（C2 在页面区外）。
  - 页头盒高 = `max(B1 行高, B2 行组高)`；B1/B2 按 bbox 垂直居中，分隔线贴盒底。
  - B3 吃剩余高度：`b3_h = page_h − header_h − readout_h − rate_h − gap×3`；盘径 `min(盒高, 盒宽−128)` 钳 [180,560]。
  - 统一 `BOX_GAP = 10`，删除散落补偿；`compact` 改 `b3_h < 180`。
- **B11 盒底与显式堆叠**：
  - B11 盒高 = 「标签行 12 + 时间墨迹高 0.62×hero」，盒底=时间字形底，`text_y = 盒底 − 0.159×hero`。
  - B18 盒高=可见内容高，去上下各 6px 留白。
  - 页面堆叠改显式 y 游标 + 每盒独立 rect（`scope_builder`）。
- **墨迹 bbox**：新增 `widgets/text_ink.rs`；页头/B11/B18 全部按墨迹定位，盒=内容墨迹边界。
- **字形位图 bbox**：`text_ink` 改用 `Glyph.uv_rect.offset/size`；数字底与竖线底 0px 差；无位图才回退 0.62/0.86em 比例。
- **20px 盒间距与页头分隔线**：`BOX_GAP` 10→20；页头盒高 = 内容墨迹区 + `HEADER_RULE_GAP`（20px）；window 的 B18→C2 同步 20px。
- **C2 两级、星盘常驻与农历补齐**：
  - C2 高：窗口高 ≥560 → 56，否则 44；44 只留图标。
  - 删除数字版分支，星盘任何高度都保留，盘径下限 180→120。
  - 页头农历恢复年/生肖（`农历 丙午年（马年）八月十三 · 月相 … · 财神 …`），仅去掉时辰。
- **页头两级与农历 tooltip**：
  - 行数按窗口高 560 两级；文本按页头可用宽 560 两级（≥560 完整、<560 精简）。
  - 宜忌 tooltip 固定位置：右缘贴页头右缘 10px、顶在页头下方 6px；全部宜忌每 5 条一行，高度自适应；所有尺寸都可 hover。
- **日期 tooltip 与农历数据**：
  - 日期 hover 弹 tooltip：ISO 周数「第 N 周」+ 节日 + 节气；位置左对齐页头下方 6px。
  - core：`TimeInfo` 新增 `lunar_jieqi` / `lunar_festival`；新增 `get_lunar_bundle_full`。
  - `DayCache` 增节气/节日字段与 `version` 门，旧缓存自动过期重算。
- **365× 与第 NNN 天**：
  - `base.json` `rate_max=365.0`、新增 `days_per_year=365`；后端整数域 1–365。
  - 倍率条端标动态 `1× / 365×`；365 档量化行「现实 1 天 = 加速 1 年」。
  - 第 N 天改三位固定「第 NNN 天」：`{day:03}` 补零，宽度恒为 `digits::text_width("000")`。
- **收口**：未跑全量测试与截图探针（按用户要求，由用户真机目测）；后续修改转入 PL021。

---

## 附录 PL021：日常业务与界面微调（2026-11-14 起，V0.6.5.2 起；V0.6.5.3 收口）

> 约定：PL020 收口后的全部修改归入本附录；条目只描述改了什么，不写轮次序号。
> 执行纪律：先改代码、后落文档；按用户要求决定是否跑测试与截图探针。

### 一、执行记录

- 2026-11-14：本组建立，等待当日业务需求。
- **抽屉四边框**：`pages/mod.rs` 抽屉分隔线从左侧单条 `line_segment` 改为 `rect_stroke`（1px `border_color`、`StrokeKind::Inside`），四边一致；设置抽屉与四个业务页共用同一段装配，一起生效。
- **GPU 暖金背光**：
  - `ring_glow` 新增 `mode 3` 矩形 SDF：`sd_rounded_box` 只取外侧，`a = (1 - d/bloom)² × alpha`，9px→8px 处归零，内部 alpha 恒 0，不盖内容。
  - 新增 `u_alpha`（整体强度）与 `u_inset`（向内扩 1 逻辑像素，压住边框与光晕之间的亚像素缝）；mode 0/1/2 传 `u_alpha=1.0`、`u_inset=0.0`，原金圈/数字底光/胶囊行为不变。
  - 新增 `paint_rect_glow`：一次 PaintCallback、一个 quad，绘制区外扩 `bloom*3+8` 并与 `content_rect` 求交，避免方形裁切。
  - 层级：`Order::Foreground` 独立层 + 客户区裁剪，光晕不被页面区、抽屉自身或任何行框切掉。
  - 参数：暖金 `accent_color`、扩散 8px、alpha 0.3。
- **抽屉开合动画**：
  - 现有 `UiState::drawer_spring`（`tools/motion.rs`，半隐式欧拉）此前只定义未使用；接入 `Pages::ui`。
  - 每帧 `step(target, dt, 4.2Hz, ζ1.0)`，`moving` 时 `request_repaint`；`t = value.clamp(0,1)`。
  - `drawer_w = 目标宽 × t`、`stage_w = page_w − drawer_w`：星盘、读数、倍率条随舞台宽连续缩放，不再一帧跳变。
  - 关闭动画以弹簧值为准（`t > 0` 就继续绘制），解决切回时钟页瞬间 `drawer_open=false` 导致抽屉被直接砍掉。
  - 抽屉整体 `set_opacity(t)` 淡入淡出；`reduce_motion` 时直接落位并清零速度。
  - compact（页宽 <760、抽屉全宽）走同一套 `t`，关闭时从全宽收到 0。
  - **关闭动画内容锁定**：`Pages` 增加 `drawer_page` / `drawer_settings`，抽屉打开时同步、关闭时保留；动画期间按保存值绘制页头与内容，不再用已切回 `Clock` 的 `self.current`。修复关闭时时钟页在舞台与抽屉各画一次、`rate_strip` 等固定 ID 冲突（egui 红框 `First/Second use of widget ID`）。
- **C2 位置固定**：`widgets/dock.rs` 删除「抽屉打开时坞居中于舞台」的 `stage_w` 逻辑，pill 始终在整窗 `avail` 居中；抽屉开合只改变 B1–B18 页面内容，C2 不再横移。
- **倒计时页 10px box 化**：
  - 抽屉通用：`page_header` 标题盒顶距抽屉顶 20px，盒高 = 24 + 0.3，墨迹底对齐盒底；内容 Frame 上边距 8→10、下边距 16→0，底部 10 交给页面自己；设置页副标题删除。
  - E2 hero：整卡一个 box，三行——第一行「下一个节日」accent 10/500 + 春节 strong 12/600（墨迹底对齐，行高 12.3）；第二行「还剩」accent 28/400 + 剩余 strong 28/600，整行右对齐；天数固定留 3 位槽宽（2 位时左侧空 1 槽），数字与「天」5px、「天」与时间 5px，秒数变化不抖宽；第三行「到期日：…」10.3px meta；左右 10、上 10、下 10、行间各 10，盒高 = 10+12.3+10+28.3+10+10.3+10 = 90.9。
  - E7 近期节日：一行一个 box，与上下间距 10。
  - E8：删除「其他目标」标题，目标列表直接进入 E9。
  - E9 目标行卡：卡高 = 名称墨迹 + 6 + 日期墨迹 + 上下 12，下限 52；卡间 10；hover 140ms 不变。
  - E15 页脚：名称:时刻 = 4:6（间距 10 从总宽扣除），字段行下方 10 放按钮行；页脚高度 = 字段实际行高 + footer_gap + 按钮实际行高 + footer_bottom；按钮底距抽屉底 20；校验错误只写日志，不显示错误行。
  - E18 按钮：去掉按压内缩 0.5px；hover 底色 140ms 从 `ink.strong` 过渡到 `ink.knob`，底部 2px 金线从中心向两侧展开；按压只降到 `ink.body`，不缩放/不位移；`reduce_motion` 直接落位。
- **五页整体 box 化（10px）**：
  - 新增 `widgets/box_stack.rs`：`BoxStack::new(ui)` 取可用区，`next(ui, h)` 返回盒 rect 并把游标推到 `bottom + 10`；`slot(h)` 只算 rect 供 scope；`inset` 给盒内 padding。所有页面不再用 `add_space` 串联区域。
  - 倒计时：E2 框=盒 / E7 角色行高 / E9 名称行高 + 6 + 日期行高 + 24 / CTA 角色行高 / 空态卡按剩余高度 / E15 由字段 + 按钮 + gap 计算，全部 rect 盒；E7 文字墨迹底贴盒底；CTA 点击区上下各扩 6px、不占布局。
  - 世界：城市行 = max(名称墨迹 + 6 + 副行墨迹, 走时墨迹) + 24，添加页脚盒 44（控件高 + padding）；空态卡画进 96 盒。
  - 天气：城市/刷新 34（控件）、错误 = meta 墨迹 + 14、hero = 温度墨迹 + 6 + 描述墨迹 + 32、metric = meta 墨迹 + 4 + 正文墨迹 + 16、逐小时 = meta 墨迹×2 + 132 + 24、七日 = meta 墨迹 + 4 + 7×22 + 8、来源 = meta 墨迹 + 8。
  - 闹钟：快捷盒 = 标题行高 + 间距 + chip 计算高（窄窗两行）、行卡 = max(时刻行高, 开关高) + 间距、空态 96、页脚由字段 + 按钮 + gap 计算；页脚标签:时间 4:6 + 按钮下行；校验错误静默写日志。
  - 设置：分区 = 标题墨迹 + 8 + 说明墨迹 + 8 + 1、只读行 = 正文墨迹 + 16、开关行 = 正文墨迹 + 4 + 说明墨迹 + 16、品牌行 = meta 墨迹 + 8；分区发丝画在盒底。
  - 空态统一 `empty::card_at`：盒 rect 由调用方给，不再自己 allocate。
- **倒计时节日交互**：
  - 数据：`chinese_calendar::year_chips(today)`（法定 holidays.json + 农历传统 + 清明 + 除夕，按日升序去重）过滤 `date > today`，取前 5；按日缓存。
  - hero 默认固定下一个春节（`derived_spring_festival`）；`CountdownPage::selected_festival` 优先，跨日自动清除。
  - E7：5 个金色可点项，间距按可用宽 clamp 4–10px；hover/选中在文字墨迹底 +1px 画 2px 金线，`motion::hover_t` 140ms 从中心展开；点击写入选中并替换 hero（名称/剩余/到期日）。
  - hero 第一行右对齐用 `Icon::Calendar`（已有 Tabler 日历字形，16px、点击区 24×24），点击清除选中恢复默认春节。
  - 用户目标列表（E9）不再排除 hero：hero 为春节/节日，用户目标全部列出。
  - 严格边界：core 新增 `chinese_calendar::upcoming_festivals(today, count)`（过滤 `> today`、截 count）；`AppInterface::get_upcoming_festivals` / `get_next_spring_festival` 作为前后端契约；`UiState.festivals` / `festivals_date` / `spring_festival` 由 `window.rs` 启动与跨日刷新，`countdown.rs` 只读快照，不再直接调用 core 日历或在前端过滤。
  - 数字高度：hero 第二行行高按 28.3，不再用 `"0"` 模板局部测量。
  - 名称高度：hero 第一行行高按 12.3，切换「春节 / 清明节」等不再改变 hero 盒高；图标 tooltip 为「来年春节」。
- **全局盒高与底对齐**：
  - `widgets/text_metrics.rs` 不再扫描字体集：盒高固定为 `字号 + 0.3px`；12px 中文实际最高约 11.6px，0.3px 覆盖常规字形差。
  - 盒顶由父布局固定，盒底 = 盒顶 + 盒高；墨迹底贴盒底，墨迹顶 = 盒顶 + 0.3 + (字号 − 实际墨迹高)。
  - 页面正文/标题/说明/日期等文本行统一底对齐；同一行多段不同字号共享固定底线；列表行与控件保留原垂直居中语义，但行高同样使用固定盒高。
  - 数字与时间串仍按 0–9 最大 advance 缓存槽宽；模板宽度固定，秒数/数值变化不抖宽。
  - 仅「第 N 天」与倒计时第二行保留居中，中心线固定；其余页面文本行不再用顶对齐。
  - `hero_name_line_h` 改为固定字号+0.3，删除代表节日名表与 `digit_ink = measure("0")` 等局部补丁；`text_ink::measure` 仍只负责把字形贴到固定基准线。
- **盒模型二次收口（V0.6.5.3，最终口径，覆盖上文同名中间值）**：
  - 页头：标题盒顶距抽屉顶 20，标题盒底到横线 10，页头高 = 20 + 24.3 + 10 = 54.3；标题按盒顶定位（墨迹顶 = 盒顶），不再用盒底反推。
  - 文字：盒内定位；单字号行盒内居中，混排共用基线（`text_ink::Ink.baseline` 由 galley `row.pos.y + glyph.pos.y` 提供，`top_for_baseline/top_for_bottom/top_for_center` 换算）；盒子位置不再由墨迹反推。
  - 按钮：内边距 10，高 = 10 + 文字盒 14.3 + 10 = 34.3（全局统一）。
  - 倒计时 E9 目标卡：10 + 名称 14.3 + 5 + 第二行 16.3 + 10 = 55.6；第二行日期 12.3 与剩余时间 16.3 混排共用基线，剩余复用 hero 槽宽，天前后 3px；删除图标贴右、对卡垂直中心。
  - 虚线框：标题盒 16.3 + 行距 5 + 正文盒 12.3 = 33.6，整块对框中心；最小高 33.6 + 10 + 10 = 53.6，低于即整块消失；高度仍为页面剩余空间（唯一浮动）。
  - 倒计时 E15 页脚：标签 12.3 + 5 + 输入 20（12px 文字上下各 4）+ 10 + 按钮 34.3 + 20 = 101.6；名称:时刻 4:6；输入框底色 `input_bg`；时刻错误在标签行右端内联。
  - 世界/天气/闹钟/设置：全部按盒高 + 盒间距排列；世界行 58.6/64.3，天气当前卡 96.6、指标 45.6、逐小时 168.3、七日 180.4，闹钟快捷盒 60.6/92.9、行卡 48.3、页脚 101.6，设置分区 45.6、只读行 30.3、开关行 46.6、尾签 20.3（均以最终代码为准）。
  - 滚动：目标行/城市行/闹钟行/设置开关行由 `BoxStack::slot` 改为 `next`，整行 rect 登记进 ScrollArea，修复最后一卡被页脚盖住、滚动条不激活。
- **倒计时输入解析与回车**：
  - `tools/countdown.rs::parse_target_text(text, now)`：`YYYY` / `YYYY-M` / `YYYY-M-D` / `M-D` / `YYYY-M-D HH:MM[:SS]`；月日 1–2 位；月 1–12、日按当月合法（含闰年）；纯日期补 00:00；无年 M-D 取下一次发生；显式过去时间由页面校验拒绝，原 24 小时门槛取消。
  - 页脚 `time_error` 状态：点添加或回车失败时在「目标时刻」标签行右端画 12px Semibold danger「输入错误！」，输入变化或成功添加后清除。
  - 回车：单行 TextEdit 回车先 `lost_focus`，用 `lost_focus + Enter` 判断；名称框时间已填则等同添加、未填则跳焦时间框；时间框回车等同添加。
- **品牌与视觉细节**：
  - 窗口/托盘/设置尾签/README/UI 文档统一「天宫时计 · ACCELWORLD Clock」「天宫时计 · 子夜星图」。
  - 近期节日 hover 光标改手指；金线顶 = 行盒底 + 2px。
  - 选中底色 = 主题 `selection` #2A3552、选中文字 = `ink.strong`，替换 egui 默认 #005C80；输入框恢复 `input_bg`。
- **死代码清理**：删除旧 `field::show` / `field_height` / `sizes` 与 `page_footer` 相关死配置；`field::show_fixed` 作为倒计时/闹钟唯一字段实现。

### 二、后续追加

- （按功能追加，条目保持「主题 + 改了什么」两段式）

---

## 附录 PL022：倒计时列表独立滚动（2026-11-14 起，V0.6.5.4 收口）

> 范围：本轮只改倒计时页；世界/闹钟同构改造随后续专项（PATCH002 / PL034）收口，天气/设置不动。
> 执行纪律：先落方案再改代码；不跑全量回归与截图探针，由用户真机目测。

### 一、目标

- **滑动区域限制在内容卡**：只有 E9 目标卡列表可滚；E2 hero 与 E7 近期节日固定在列表上方，不参与滚动。
- **兜底**：列表视口高 < 一张目标卡（55.6）→ 整个列表不画；滑杆、渐隐、三角一并消失。
- **空态与滚动无关**：无目标时不创建 ScrollArea；CTA + 虚线框静态占“固定头到页脚之间”的矩形，沿用 53.6 最小高规则。
- **滑杆**：自绘 4px 金色浮钮，位置在卡片右缘 +8px（右边距 8/4/8 居中）；原生滑杆隐藏；最小拇指 16px，可拖拽。
- **渐隐**：上下各 16px；贴顶/贴底时对应一侧不画；边缘态 100ms、回落 1s，跟随 `reduce_motion`；egui 自带 20px 渐隐置零。
- **三角**：上下各一，9px 图形、内缩 6px、金色、水平居中、不拦点击；只在滚动时按 1s 呼吸（1→0.35→1），停手 800ms 后常亮。
- **换序**：本轮不做（需 core 排序命令与持久化，单独立项）。

### 二、结构

```text
drawer
├ PageHeader                 54.3
├ 内容上边距                  10
├ 固定头
│   ├ E2 hero                90.9
│   ├ 10
│   └ E7 近期节日             12.3
├ 10
├ 列表视口（唯一滚动区）
│   └ E9 目标卡 / 兜底隐藏
├ 10
└ E15 页脚                  101.6
```

### 三、实现

1. 新增 `widgets/scroll_kit.rs`：`apply_style`（关掉 egui 自带 20px 渐隐）、`paint_fade`（Mesh 渐变到 `card_bg`，上下各多画 1px 压缝）、`paint_hints`（painter 三角形，透明度由调用方给）。
2. `widgets/mod.rs` 挂模块。
3. `pages/countdown.rs::ui`：先算固定头高度并画 hero/节日，再算列表矩形；目标卡分支走 ScrollArea（原生滑杆隐藏）+ scroll_kit，空态分支直接静态绘制；`target_row_height(ui)` 抽函数，绘制与兜底共用；兜底 `list_h + 0.5 >= row_h`；`draw_list_scroll` 画渐隐/三角/卡片外侧金色浮钮，并处理浮钮拖拽回写。
4. `ui.json`：新增 `scroll_bar_w` / `scroll_bar_gap` / `scroll_handle_min` / `scroll_fade` / `scroll_hint_icon` / `scroll_hint_inset` / `scroll_hint_alpha_x100`；`motion` 新增 `scroll_fade_ms` / `scroll_edge_ms` / `scroll_hint_blink_ms`。
5. 文档与版本：`x.progress.md` PL022、UI 术语表与标注图、README / `w.study.md` / `m.milestone.md` 同步；`base.json` → 0.6.5.4。

### 四、数值核算

`body = page_h − 175.9`，固定头 `= 90.9 + 10 + 12.3 + 10 = 123.2`。

| 窗口高      | page_h | body  | 列表高 | 结果      |
| ----------- | ------ | ----- | ------ | --------- |
| 420（最小） | 336    | 160.1 | 36.9   | 整块隐藏  |
| 440         | 356    | 180.1 | 56.9   | 1 张      |
| 560         | 464    | 288.1 | 164.9  | 2 张 + 余 |
| 640（默认） | 544    | 368.1 | 244.9  | 3 张 + 半 |
| 820（最大） | 724    | 548.1 | 424.9  | 6 张 + 余 |

门槛约 439px 窗口高；最小窗 420 时列表隐藏是固定头的必然结果。

### 五、风险与取舍

- 滚轮悬在 hero/节日行上不滚列表（egui 事件归属）；本轮接受，后续需要再做滚轮转发。
- 空态 CTA 与列表矩形同裁切：视口过小时 CTA 也一起消失。
- 世界/闹钟仍是默认 2px 原生浮杆，等下一轮统一成倒计时这套。
- 渐隐颜色取抽屉底 `card_bg`；目标卡同色，实际效果是文字与描边渐隐、卡面本身不变色。
- 金色浮钮在卡片外侧，拖拽回写走 `vertical_scroll_offset`，内容跟手有一帧延迟。
- 三角呼吸只在滚动窗口内重绘；静止后不再请求重绘，避免空转。

### 六、执行记录（V0.6.5.4）

- 新增 `widgets/scroll_kit.rs`：`apply_style` 关掉 egui 自带 20px/0.5 渐隐（它会和自绘 16px 在 16px 处叠出硬台阶）；`paint_fade` 用四顶点 Mesh 从 `card_bg` 不透明渐到透明，上下各多画 1px 并放宽裁剪压住半像素缝；`paint_hints` 用 `Shape::convex_polygon` 画 9px 三角，透明度由调用方给。
- `pages/countdown.rs`：`header_h = hero + 10 + 节日行 + 10`，固定头用独立 `scope_builder` 并裁到 body；列表矩形 = body 余下部分；空态分支不再创建 ScrollArea；目标分支先算 `target_row_height(ui)` 再按 `list_h + 0.5 >= row_h` 兜底；`ScrollArea` 固定 `id_salt("countdown_list")` 并隐藏原生滑杆；`draw_list_scroll` 画渐隐/三角/卡片右缘 +8px（右边距 8/4/8 居中）的 4px 金色浮钮（拖拽写回 `scroll_override`）；三角在滚动后 800ms 内按 1s 呼吸，其余时间常亮。
- `ui.json` 新增 layout `scroll_bar_w` / `scroll_bar_gap` / `scroll_handle_min` / `scroll_fade` / `scroll_hint_icon` / `scroll_hint_inset` / `scroll_hint_alpha_x100`，motion `scroll_fade_ms` / `scroll_edge_ms` / `scroll_hint_blink_ms`。
- 未跑全量测试与截图探针；已构建并拉起，待用户真机目测。

### 七、视觉走查修订（2026-11-15）

- **底部横线**：egui 0.37 的 `ScrollStyle` 自带 20px / 0.5 渐隐，和自绘 14px 叠在一起，在 14px 处留下一条硬台阶；`apply_style` 把 `fade.strength` 置 0，只留自绘层；渐隐带上下各多画 1px 并放宽裁剪，压住裁剪边的半像素缝。
- **渐隐高度**：14px → 16px（上下同值），贴边仍收为 0。
- **滑杆**：原生滑杆隐藏，改自绘 4px 金色浮钮；位置由“卡片右缘 +10px”改为 **+8px**，右边距 8 / 4 / 8 居中，杆中心到卡片右缘与抽屉右边框各 10px；命中域左右各放宽 6px，拖拽回写 `vertical_scroll_offset`。
- **三角闪烁**：从静态改为只在滚动时呼吸；偏移一变化续 800ms 窗口，窗口内 1s 一周期（1→0.35→1），停手回常亮 0.8；`reduce_motion` 直接常亮。

---

## 附录 PL023：文字盒统一与五页盒子对齐（2026-11-15 起，V0.6.5.5 收口）

> 依据：`AGENTS.md`「文字盒与盒子对齐（强制基准，2026-11-15 定案，不得更改）」。
> 范围：全局文字盒内核 → 控件 → 时钟页 → 倒计时 / 世界 / 天气 / 闹钟 / 设置 → 配置、探针、测试、文档。
> 执行纪律：先 P0 内核，再 P1 控件，再 P2 时钟，再 P3 其他页，最后 P4 配置/测试/文档；每批构建 + 定向测试 + 探针；不跑无关全量。
> 起点：`HEAD e3fc897`（V0.6.5.4）。工作区已有未提交的 3px / 5px 页头与 `layout_probe`，P0 时合并，不另起炉灶。

### 一、唯一基准

```text
盒高     = 字号 + 0.3（上） + 0.2（下） = 字号 + 0.5
盒顶     = 盒底 − 盒高
盒中线   = 盒顶 + 盒高 / 2
盒内基线 = 盒底 − 0.2
```

- **盒底不是裁切边界**：0.2px 只是排版余量；英文 g/p/y 等真实字形下探允许画出盒底，盒子与父盒都不得因此裁切文字。
- **默认垂直对齐 = 盒底对盒底**：混排行盒高 = 各文字盒高的最大值；各子盒底边对齐行盒底边；基线只在盒内，不参与外部对齐。
- **明确居中 = 文字字墨中线对盒子中线**：文字是主动方；混排时每个不同字号各自拿自己的字墨中线对同一盒子中线，允许基线不同；不得用 padding 补偿高度来伪造居中。
- **盒子间对齐只允许盒子数值**：`top / center.y / bottom / left / center.x / right`；不得出现字墨 bbox、基线、字号、cap height、0.62/0.86/1.24 等比例作为对齐参数。
- **一层嵌套**：容器盒 + 子盒；子盒内只放文字/图形，不再套盒。
- **原生控件也必须进盒**：TextEdit、原生 label、图表标注等外层必须有明确盒子；原生尺寸可以不变，但位置、对齐、间距只走盒子数值。
- **非文字元素同样盒子化**：星盘、按钮、胶囊等与文字盒同级；只设下限的尺寸不设上限。
- **字宽防抖不变**：数字槽宽取 0–9 最大 advance，按字号/字族缓存，下限 `字号 × 0.5`；数字/字母 1.0 槽，冒号/句点/空格 0.45 槽。

### 二、目标数值

| 项目                              | 当前                             | 目标                                             |
| --------------------------------- | -------------------------------- | ------------------------------------------------ |
| 页头内容                          | 27.6                             | **28.0**（14.5 / 12.5+3+12.5）                   |
| 页头块                            | 33.6                             | **34.0** = 28.0 + 5 + 1                          |
| 日期盒 / 农历单行盒               | 14.3 / 12.3                      | **14.5 / 12.5**                                  |
| 页头横线                          | 42.6..43.6                       | **43.0..44.0**（页面顶 10 起算）                 |
| 表盘盒                            | `min(高, 宽−128).clamp(120,560)` | **`min(剩余高, 页宽−164).max(120)`，无上限**     |
| 可见盘 / 圈厚                     | 盒−36 / 7                        | **盒−20 / 10**                                   |
| 药丸                              | 52×22/r11，距可见盘 30           | **同尺寸 token；外缘距内容边 10，内缘距盘盒 20** |
| 读数（hero 44）                   | 54.3                             | **62.0** = 12.5 + 5 + 44.5                       |
| 倍率条                            | 50（断点）                       | **86.5** = 14.5+10+24+10+11.5+5+11.5             |
| 抽屉页头                          | 54.3                             | **54.5** = 20 + 24.5 + 10                        |
| 字段                              | 37.3                             | **38.0** = 12.5 + 5 + 20.5                       |
| 主按钮                            | 38.6（运行时）                   | **34.5** = 10 + 14.5 + 10                        |
| 下拉                              | 30.5                             | **26.5** = 14.5 + 12                             |
| chip                              | 约 30.5                          | **26.5** = 14.5 + 12                             |
| 倒计时 hero                       | 90.9                             | **91.5** = 10+12.5+10+28.5+10+10.5+10            |
| 倒计时目标行                      | 55.6                             | **56.0** = 10+14.5+5+16.5+10                     |
| 倒计时页脚                        | 101.6                            | **102.5** = 12.5+5+20.5+10+34.5+20               |
| 空态最小高                        | 53.6                             | **54.0** = 16.5+5+12.5+20                        |
| 世界城市行                        | 58.6 / 64.3                      | **59.0 / 64.5**                                  |
| 天气 hero / 指标 / 逐小时 / 七日  | 96.6 / 46.6 / 168.3 / 180.4      | **97.0 / 47.0 / 168.5 / 182.0**                  |
| 闹钟行                            | 48.3                             | **48.5** = 12+24.5+12                            |
| 闹钟快捷盒                        | 58.6 / 88.9                      | **59.0 / 89.5**                                  |
| 设置分区 / 只读行 / 开关行 / 品牌 | 45.6 / 30.3 / 46.6 / 20.3        | **46.0 / 30.5 / 47.0 / 20.5**                    |

### 三、P0：文字盒内核

#### P0-1 `widgets/text_metrics.rs`

- `RESERVE = 0.3` 拆为 `TOP_RESERVE = 0.3`、`BOTTOM_RESERVE = 0.2`。
- `height(ctx, font, kind)` 返回 `font.size + TOP_RESERVE + BOTTOM_RESERVE`（= 字号 + 0.5）。
- **删除 `line_height()`**；5 个消费点全部改 `height()`：`chip`、`primary_button`、`select`、`world` 页脚、`weather` 数据源行。
- `digit_cell()` 不动：0–9 最大 advance，按字号/字族缓存，下限字号×0.5。
- 说明区改为：0.3 在字顶上方，0.2 在基线下方；盒高与字形无关；字宽防抖单列。

#### P0-2 `widgets/text_ink.rs`

```rust
pub struct Ink {
    pub h: f32,          // 盒高 = 字号 + 0.5
    pub baseline: f32,   // galley 顶 → 行排版基线（字体度量）
    pub ink_top: f32,    // galley 顶 → 整串字墨顶（仅明确居中用）
    pub ink_bottom: f32, // galley 顶 → 整串字墨底（仅明确居中用）
}
```

- `measure(ui, text, font, kind)`：`layout_no_wrap` 取 galley；`baseline = row.pos.y + 首个 glyph.pos.y`（同一行所有字形共用，这是**行排版基线**，不是首位图 bbox）；整串字墨 bbox 取所有 glyph `uv_rect` 的并集，仅服务“明确居中”。
- `h = font.size + 0.5`，与文本、字形无关。
- `top_for_baseline(target) = target − baseline`。
- `top_for_bottom(bottom) = top_for_baseline(bottom − 0.2)`。
- `top_for_center(center) = top_for_baseline(center + (ascent − descent)/2)`，其中 `ascent = baseline − ink_top`、`descent = ink_bottom − baseline`；无字墨（空串/空格）直接返回盒顶。
- **删除 `descent()`、`below()`、`top_pad` / `bottom_pad` / `center_offset`**。
- `ink_from_galley` 复用同一提取逻辑。
- 说明区：盒高与基线只由字号 + 规范常量决定；字墨 bbox 只用于明确居中；不做首字 bbox；不裁切。

#### P0-3 `widgets/digits.rs`

- `draw_bottom(painter, box_bottom, text, font, color) -> Rect`：`y = ink.top_for_bottom(box_bottom)`；逐字符槽宽绘制；返回盒子矩形 `Rect(x, box_bottom − h, total, h)`。
- `draw_center(painter, box_center, text, font, color) -> Rect`：`y = ink.top_for_center(box_center)`；返回盒子矩形 `Rect(x, box_center − h/2, total, h)`。
- 删除 `draw_centered` / `draw_centered_ink`；所有调用点按语义改成 `draw_bottom` 或 `draw_center`。
- 删除 0.62 / 0.86 / 1.24 返回矩形；槽宽与 `slot_ratio` 不变。

#### P0-4 `layout_probe.rs`

- `[INK]` 改为 `[BOX]`：打印 `x / y（盒顶）/ w / h（字号+0.5）/ box_bottom / baseline（盒底−0.2）`。
- 明确居中的文字另打 `[CENTER]`：`box_center / ink_center / baseline`。
- `[RECT]` 保留；星盘、药丸、轨道等形状用实际绘制矩形。
- 文档头改为“打印盒子与实际绘制矩形”，不再写“字墨 bbox”。

### 四、P1：控件盒子

| 控件                | 改法                                                                                                            | 目标高      |
| ------------------- | --------------------------------------------------------------------------------------------------------------- | ----------- |
| `chip.rs`           | `chip_height = max(height(meta), height(body)) + 2×chip_pad_y`；label/value 共用内容盒底，各自 `top_for_bottom` | 26.5        |
| `primary_button.rs` | `height = height(body) + 2×button_pad_y`；文字 `top_for_center(按钮盒中线)`                                     | 34.5        |
| `select.rs`         | `height = height(body) + 2×select_pad_y`；触发器/选项 `top_for_center(盒中线)`                                  | 26.5        |
| `field.rs`          | 输入框 = `height(meta) + 2×field_input_pad`；label 盒底对齐                                                     | 38.0        |
| `page_header.rs`    | 标题盒 24.5 / 副标题盒 12.5；标题盒顶贴页头盒顶；删除 `top_pad` 锚点                                            | 54.5        |
| `empty.rs`          | 内容块 = 标题盒 16.5 + 5 + 正文盒 12.5；块盒中线对虚线框中线；两行各自盒底                                      | 54.0        |
| `dock.rs`           | 项盒拆图标盒 + 标签盒（11.5）；标签盒底对齐；去掉 `center+3` 偏移                                               | 标签 11.5   |
| `toast.rs`          | 标题盒 14.5 + 正文盒 12.5；多行正文按行盒数计高；不再用原生 label                                               | 14.5 / 12.5 |

- **删除 `line_height` 后不补 padding**：按钮 38.6→34.5、下拉 30.5→26.5、chip 30.5→26.5；变矮是允许的，文字按“字墨中线 = 新盒中线”重新居中。若看起来不居中，修 `top_for_center`，不加 padding。
- 原生 `TextEdit` 保留在输入盒内；原生尺寸可以不变，但输入盒高度与位置走盒子。
- 原生 `ui.label`（世界页脚、天气错误行、toast）全部外包文字盒或改 `painter.text`；图表标注进曲线盒的子文字盒。

### 五、P2：时钟页

#### P2-1 页头

- 日期盒 14.5；农历 12.5 + 3 + 12.5 = 28.0；内容高 28.0；块高 34.0。
- 左日期盒底 = 共同盒底；右农历两行各自盒底；`top_for_bottom`。
- 盒底 + 5 空气 + 1px 横线；线顶 = 盒底 + 5，线在 5px 之外。
- 一线跌落：内容高 = max(14.5, 12.5) = 14.5；块高 20.5。
- 删除 `b1/meta` 的墨迹 bbox 依赖；保留 `Ink` 仅用于 `top_for_bottom` 与宽度。

#### P2-2 星盘

```text
每侧占位 = 内容边→药丸 10 + 药丸 52 + 药丸→盘盒 20 = 82
盘盒边长 = min(B3 剩余高, 页宽 − 2×82).max(120)   // 无上限
可见盘径 = 盘盒边长 − 20
```

- `DIAL_SIDE_W`：64 → **82**；删除 `clamp(120, 560)` 的上限。
- `outer_r = 盘盒边长/2 − 10`；刻度外缘贴可见盘。
- 金圈：厚度 0–10，内缘贴可见盘，外缘最多到盘盒边；`r = visible_r + thickness/2`，不再 `+1`。
- 光晕：在盘盒外绘制；`draw_dial` 不建 b3 裁剪；页面四周已有 ≥7px 余量。
- 药丸：52×22 / r11 / 字号 11（盒 11.5）全部 token；内缘距盘盒 20，外缘距内容边 10；三盒盒中线对齐；文字字墨中线 = 药丸盒中线。
- 12/3/6/9 数字：字号 18（盒 18.5）；字墨中线 = 极坐标点（明确居中）。
- 竖屏：宽度受限时盘盒边长 = 页宽 − 164，盘盒高度跟随；B3 带仍吃剩余高度，盘盒正方形居中，多出的是上下空气，不撑破左右。

#### P2-3 读数

```text
盒高 = 标签盒 12.5 + 5 + 数值行盒 max(hero+0.5, real+0.5, 18.5)
```

- 标签“加速/现实”盒底对齐标签行盒底。
- 加速时间、现实时间、第 N 天三个盒底边对齐数值行盒底；各自 `top_for_bottom(area.bottom())`；数字走 `draw_bottom`。
- 删除 `27 + 0.62×hero`、`hero_center`、`real_center`、`cn_center`。
- 中线从标签盒顶到数值行盒底（盒值）。
- hero 44 时读数 62.0；hero 56 时 74.0；hero 36 时 54.0。

#### P2-4 倍率条

```text
86.5 = 标签行 14.5 + 10 + 轨道盒 24 + 10 + 端标盒 11.5 + 5 + 量化盒 11.5
```

- 标签行：`倍率` 12（12.5 盒）/ `×365` 14（14.5 盒）盒底对齐。
- 轨道盒 24；6px 轨在盒内垂直居中（上下各 9）。
- 端标行：`1×` / `365×` 11（11.5 盒）盒底对齐。
- 量化行：11（11.5 盒）盒底对齐，水平居中。
- 删除 `s = ((h+12)/78)`、`0.36`、`0.60`、按断点缩放；字体固定 12/14/11。
- `rate_strip::height() = 86.5`；`show` 不再接收按断点变化的 `height`。

#### P2-5 页面堆叠

```text
页面顶 10
├ 页头块 34.0（含 5+1 线）
├ 20
├ B3 星盘带（吃剩余高度）
├ 20
├ 读数（12.5+5+max）
├ 20
└ 倍率 86.5
页面底 = 坞顶 − 20
```

- `ClockMetrics` 保留 hero/real 断点；删除 `rate_h` 断点；`readout_h` 由盒子算。
- `b3_h = page_h − header_h − readout_h − RATE_H − 3×20`。

### 六、P3：其他页

#### P3-1 倒计时

- `hero_height = 91.5`：10 + 12.5 + 10 + 28.5 + 10 + 10.5 + 10。
- hero 第一行“下一个节日”/节日名盒底对齐；第二行“还剩”/剩余数字/“天”共用数值行盒底，数字走 `draw_bottom`；第三行到期日盒底。
- `target_row_height = 56.0`：10 + 14.5 + 5 + 16.5 + 10；名称/日期盒底；剩余数字 `draw_bottom(line2_bottom)`；“天”盒底。
- `footer_height = 102.5`：12.5 + 5 + 20.5 + 10 + 34.5 + 20。
- 空态最小高 54.0；CTA 盒 14.5。
- 固定头 = 91.5 + 10 + 12.5 + 10 = 124.0；列表视口 = page_h − 54.5 − 10 − 124.0 − 102.5 − 10 = page_h − 301.0（代码按实际盒高算，此数只入文档）。

#### P3-2 世界

- 页脚高 = `max(select 26.5, height(meta) 12.5) + 8 = 34.5`。
- 城市行：名称盒 16.5 + 6 + 副行盒 12.5 / 基准 chip 18；走时盒 24.5；行高 59.0 / 64.5。
- 名称盒底、副行盒底、提示盒底；基准 chip 文字字墨中线 = chip 盒中线；走时 `draw_bottom(walk_box.bottom())`。
- 删除 `line_height` 与 `LEFT_CENTER`。

#### P3-3 天气

- `temp_h = 44.5`、`desc_h = 14.5`；hero = 44.5 + 6 + 14.5 + 32 = 97.0。
- 指标 = 12.5 + 4 + 14.5 + 16 = 47.0；逐小时 = 12.5 + 132 + 24 = 168.5；七日 = 12.5 + 4 + 7×22.5 + 8 = 182.0；数据源 = 12.5 + 8 = 20.5。
- 温度/描述/指标/七日文字全部按各自盒底；删除 `draw_centered_ink`、`LEFT_CENTER`。
- 图表标注：曲线盒 + 子文字盒；位置走图表盒坐标，字墨中线对标注点（明确居中）。

#### P3-4 闹钟

- 快捷盒：宽窗 12.5 + 4 + 26.5 + 16 = 59.0；窄窗 12.5 + 4 + 26.5 + 4 + 26.5 + 16 = 89.5。
- 行高 48.5 = 12 + 24.5 + 12；时刻盒底/标签盒底；开关保持原盒。
- 页脚 102.5；快捷标签盒底；快捷 chip 文字字墨中线 = chip 盒中线。
- 删除 `LEFT_CENTER` / `CENTER_CENTER` 文案。

#### P3-5 设置

- 分区 = 16.5 + 8 + 12.5 + 8 + 1 = 46.0；只读行 = 14.5 + 16 = 30.5；开关行 = 14.5 + 4 + 12.5 + 16 = 47.0；品牌行 = 12.5 + 8 = 20.5。
- 分区标题/说明各自盒底；只读行左右文字共用行内文字盒底；开关行标题/说明盒底；品牌盒底。
- 删除 `LEFT_CENTER` / `RIGHT_CENTER`。

### 七、P4：配置、探针、测试、文档

#### 配置 token（`rs/config/static/ui.json`）

- 既有：`clock_header_date_size=14`、`clock_header_line_gap=3`、`clock_header_rule_gap=5`、`clock_header_rule_w=1`。
- 新增：`clock_dial_ring=10`、`clock_pill_w=52`、`clock_pill_h=22`、`clock_pill_radius=11`、`clock_pill_font_size=11`、`clock_pill_dial_gap=20`、`clock_readout_label_gap=5`、`rate_track_box=24`、`rate_track=6`、`rate_label_track_gap=10`、`rate_track_ticks_gap=10`、`rate_ticks_quant_gap=5`、`rate_width_max=360`。
- 既有可复用：`button_pad_y=10`、`select_pad_y=6`、`chip_pad_y=6`、`field_input_pad=4`、`page_header_top=20`、`page_header_bottom=10`。
- `0.3 / 0.2` 是规范常量，放 `text_metrics`，不做运行期 token。

#### 探针

- 开关 `ACCELWORLD_LAYOUT_PROBE=1`。
- 974×678 期望（抽屉关）：

```text
[BOX] clock.date        x=28.0  y=23.5  h=14.5  box_bottom=38.0  baseline=37.8
[BOX] clock.lunar1      x=...   y=10.0  h=12.5  box_bottom=22.5  baseline=22.3
[BOX] clock.lunar2      x=...   y=25.5  h=12.5  box_bottom=38.0  baseline=37.8
[RECT] clock.rule       y=43.0  h=1.0
[RECT] clock.dial_box   64.0..403.9（边长 339.9）
[RECT] clock.dial_visible 74.0..393.9（319.9）
[BOX] clock.ro_label    12.5 盒
[BOX] clock.ro_accel    box_bottom=485.9  h=44.5
[BOX] clock.ro_real     box_bottom=485.9  h=30.5
[BOX] clock.ro_day      box_bottom=485.9  h=18.5
[BOX] rate.label_row    h=14.5
[RECT] rate.track_box   h=24.0（内部轨 h=6.0）
[BOX] rate.ticks        h=11.5
[BOX] rate.quant        h=11.5
```

- 探针只打印盒子/实际绘制矩形；真实字形下探超出盒底时打印 `ink_bottom > box_bottom`，仅记录，不失败、不裁切。

#### 单测

- `height(12.0)=12.5`、`height(14.0)=14.5`、`height(24.0)=24.5`、`height(44.0)=44.5`。
- `top_for_bottom(bottom)` 的基线 = `bottom − 0.2`（CJK / Digits）。
- 混排 12/18：共用盒底时基线相同；明确居中时字墨中线 = 盒中线、两条基线不同。
- 页头：两行 28.0 / 一行 14.5；块 34.0 / 20.5。
- 读数：`readout_h(44,30)=62.0`；`readout_h(56,36)=74.0`；`readout_h(36,26)=54.0`。
- 倍率：`rate_strip::height()=86.5`；内部四行盒高 14.5/24/11.5/11.5。
- `dial_diameter`：高度限制 `dial_diameter(1000,400)=400`；宽度限制 `dial_diameter(500,800)=336`；下限 `dial_diameter(200,100)=120`；无上限 `dial_diameter(2000,1000)=1000`。
- 页头 54.5；字段 38.0；按钮 34.5；下拉 26.5；chip 26.5；hero 91.5；目标行 56.0；页脚 102.5；空态 54.0。
- 世界 59.0/64.5；天气 97.0/47.0/168.5/182.0；闹钟 48.5/59.0/89.5；设置 46.0/30.5/47.0/20.5。
- 静态门：`rg` 确认代码不再出现 `0.62|0.86|1.24|line_height|27 \+ 0\.62`（注释除外）。

#### 验证

- `cargo fmt --all`；`cargo build -p accel-app`；`cargo test --workspace`（结果行全量显示）；`pwsh rs/ci.ps1` 四关卡。
- `ACCELWORLD_LAYOUT_PROBE=1` + `ACCELWORLD_UI_SHOT_GEOMETRY=974x678` 跑时钟/倒计时，核对 `[BOX]`。
- 竖屏 600×900 截图：盘盒 416、可见盘 396、药丸链 10+52+20 两侧对称。
- 截图矩阵 520/760/900/1200 + 600×900；用户桌面走查终审。

#### 文档

- 同步 `u.UI_GLOSSARY.md`、`u.UI_MAP.html`、`w.study.md`、README（如涉及）与所有改动文件的模块头 / `说明区`。
- 历史记录 `x.progress.md`、`z.plan.md`、`m.milestone.md` 不改旧条目；只在本附录追加 PL023。
- 删除现行文档与注释中的“墨迹 bbox / 共用基线 / 27 + 0.62×hero / 0.36 / 0.60 / 0.86 / 1.24 / line_height”旧口径。

### 八、页面结构

```text
时钟页
页面顶 10
├ 页头盒 34.0
│   ├ 左日期盒 14.5（底对齐）
│   └ 右农历盒 28.0（12.5 + 3 + 12.5）
├ 20
├ 星盘盒（边长 min(剩余高, 页宽−164)，≥120）
│   ├ 可见盘（盒−20）
│   ├ 金圈 0..10
│   ├ AM 药丸 52×22
│   └ PM 药丸 52×22
├ 20
├ 读数盒（12.5 + 5 + max(hero+0.5, real+0.5, 18.5)）
│   ├ 标签行 12.5
│   ├ 5
│   └ 数值行（三盒底对齐）
├ 20
└ 倍率盒 86.5
    ├ 标签行 14.5
    ├ 10
    ├ 轨道盒 24
    ├ 10
    ├ 端标行 11.5
    ├ 5
    └ 量化行 11.5
```

- 抽屉页：页头 54.5 + 内容上边距 10 + 正文 + 页脚。
- 倒计时列表视口 = page_h − 301.0（按实际盒高算）。
- 世界/天气/闹钟/设置按第三节的盒高 + 10 间距堆叠。

### 九、风险与裁决

- **0.2px 下探**：允许画出盒底，不裁切；探针记录超差，不判失败。若未来要求“任何字符不得低于盒底”，改字体真实 descent，另立方案。
- **控件变矮**：按钮/下拉/chip 变矮是删 `line_height` 的预期结果；不补 padding；居中不对就修居中算法。
- **星盘无上限**：宽度不足时由 `页宽−164` 封顶，高度跟随；B3 带的多余高度是空气，不撑破内容。
- **原生控件**：全部进盒；不再登记“原生例外”。
- **工作区**：起点已有未提交改动；P0 合并后再提交，避免半套高度。
- **版本**：已按提交规范 bump patch（0.6.5.4 → **0.6.5.5**）；提交由用户审阅后自行执行；AI 不执行 git 写操作。

### 十、执行顺序

1. P0 内核 + 单测；构建；时钟/倒计时探针。
2. P1 控件；构建；截图对照控件高度与居中。
3. P2 时钟；构建；974×678 + 600×900 探针/截图。
4. P3 其他四页；构建；逐页截图。
5. P4 token/注释/文档/全量测试/CI；用户桌面走查；提交草稿。

### 十一、执行记录（2026-11-15）

- 文字盒内核：`Ink` 只保留 `h + baseline`；默认盒底路径按 `(字号, 字族, ppp)` 缓存字体基线，不再 layout 文本、不再读任何 bbox；只有“明确居中”分支 `top_for_center` 读一次整串字墨并集。
- `digits`：`draw_bottom` 用字体度量；`draw_center` 用实际文本的字墨并集；删除旧 `draw_centered / draw_centered_ink` 与 0.62/0.86/1.24。
- 原生 label 清零：时钟加载态、世界页脚、天气错误行/重试、逐小时时间轴、极值/“现在”标注、toast 标题/正文全部进盒；toast 关闭改 Tabler Close 图标。
- 防漂移：`rate_strip::height()` 由字体盒 + token 计算；`DIAL_SIDE_W` 与药丸 token 单测对齐；`clock_metrics` 标签盒高由 meta 字号算。
- 探针制度化：`ACCELWORLD_LAYOUT_PROBE=1` 输出 `[BOX]/[RECT]`；`ACCELWORLD_TEXT_PROBE=1` 输出 `[TEXT]`（盒/基线/字体 descent/alpha 8-32-96 墨迹底）；`ACCELWORLD_TEXT_MATRIX=1` 启动时输出 `[GLYPH]/[GLYPHMAX]` 下探矩阵，样本与字号可用 `ACCELWORLD_TEXT_PROBE_TEXT` / `ACCELWORLD_TEXT_PROBE_SIZES` 覆盖。
- 字号 6 档 token 化（PL023.35）：`ui.json scale` 只留 `hero 72 / display 42 / title 28 / section 20 / body 16 / meta 12`；旧 10/11/14/18/24/28/40/44 全部映射到六档；`clock_header_date_size`、`clock_pill_font_size` 删除改读 `body/meta`；读数大数断点 56/48/44/40/36、36/32/28/28/24 移入 `layout.readout_*`；检验口径：`rg` 扫 `font_(regular|medium|semibold)\([0-9]`、`digit_font\([0-9]`、`FontId::(new|proportional)\([0-9]` 零命中，`font_size("...")` 键集合 ⊆ 六档。
- 验证：`cargo test --workspace` = 86 app + 1 bin + 117 core；`clippy -D warnings` 零错误；`ci.ps1` ALL_GREEN；974×678 与 600×820 探针、520/760/900/1200 截图矩阵通过。
- 剩余：无；版本已 bump 到 0.6.5.5，提交草稿待用户审核后自行执行 git 写操作。

### 十二、后续方案：字体组合参数表与三线基线（2026-11-16 立项，已实施）

#### 目标

- 把“字号 → 盒高 / 基线 / 中文下探”从代码常量改为按字体组合查表。
- 三线对齐成为唯一规则：排版基线 `P` 加 `dy` 得到优化基线 `O`，`O` 对齐盒子基线 `B`。
- 换字体只换表，不改公式；英文、数字的 `dy` 预留在表里，当前为 0。

#### 数据表

`ui.json` 新增 `font_profile`，键 = `font_family + font_family_digits`：

```json
"font_profile": {
  "active": "misans_bahnschrift",
  "profiles": {
    "misans_bahnschrift": {
      "grid": 0.8,
      "top_ratio": 0.2,
      "bottom_ratio": 0.1,
      "sizes": {
        "meta":    { "size": 12, "cjk_ink_grids": 14, "latin_ink_grids": 12, "trim_grids_latin": 2,  "dy_cjk_grids": 1, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "body":    { "size": 16, "cjk_ink_grids": 19, "latin_ink_grids": 15, "trim_grids_latin": 4,  "dy_cjk_grids": 2, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "section": { "size": 20, "cjk_ink_grids": 24, "latin_ink_grids": 19, "trim_grids_latin": 5,  "dy_cjk_grids": 2, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "title":   { "size": 28, "cjk_ink_grids": 34, "latin_ink_grids": 27, "trim_grids_latin": 7,  "dy_cjk_grids": 3, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "display": { "size": 40, "cjk_ink_grids": 48, "latin_ink_grids": 38, "trim_grids_latin": 10, "dy_cjk_grids": 4, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 2 },
        "hero":    { "size": 72, "cjk_ink_grids": 86, "latin_ink_grids": 68, "trim_grids_latin": 18, "dy_cjk_grids": 8, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 4 },
        "readout_hero_lg":  { "size": 56, "cjk_ink_grids": 67, "latin_ink_grids": 53, "trim_grids_latin": 14, "dy_cjk_grids": 5, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 3 },
        "readout_hero_md":  { "size": 48, "cjk_ink_grids": 57, "latin_ink_grids": 45, "trim_grids_latin": 12, "dy_cjk_grids": 4, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 3 },
        "readout_hero_sm":  { "size": 44, "cjk_ink_grids": 53, "latin_ink_grids": 42, "trim_grids_latin": 11, "dy_cjk_grids": 4, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 2 },
        "readout_hero_xs":  { "size": 40, "cjk_ink_grids": 48, "latin_ink_grids": 38, "trim_grids_latin": 10, "dy_cjk_grids": 4, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 2 },
        "readout_hero_xxs": { "size": 36, "cjk_ink_grids": 43, "latin_ink_grids": 34, "trim_grids_latin": 9,  "dy_cjk_grids": 3, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 2 },
        "readout_real_lg":  { "size": 36, "cjk_ink_grids": 43, "latin_ink_grids": 34, "trim_grids_latin": 9,  "dy_cjk_grids": 3, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 2 },
        "readout_real_md":  { "size": 32, "cjk_ink_grids": 39, "latin_ink_grids": 30, "trim_grids_latin": 9,  "dy_cjk_grids": 4, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "readout_real_sm":  { "size": 28, "cjk_ink_grids": 34, "latin_ink_grids": 27, "trim_grids_latin": 7,  "dy_cjk_grids": 3, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "readout_real_xs":  { "size": 28, "cjk_ink_grids": 34, "latin_ink_grids": 27, "trim_grids_latin": 7,  "dy_cjk_grids": 3, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 },
        "readout_real_xxs": { "size": 24, "cjk_ink_grids": 29, "latin_ink_grids": 23, "trim_grids_latin": 6,  "dy_cjk_grids": 3, "dy_latin_grids": 0, "dy_digit_grids": 0, "trim_grids": 1 }
      }
    }
  }
}
```

#### 三线

```text
盒子基线 B   = 盒底 − bottom
优化基线 O   = B
排版基线 P   = O − dy
              P_cjk + dy_cjk = P_latin + dy_latin = P_digit + dy_digit = B
```

- 中文：`dy_cjk` 上移排版基线，实体墨迹底落在 `B`。
- 英文、数字：当前 `dy = 0`，排版基线直接等于 `B`。
- 渲染用 `P` 定位 galley；`B` 只做对齐目标，不直接绘制。

#### 盒高与 trim_grids

三个写死常量：

```text
grid         = 0.8
top_ratio    = 0.2
bottom_ratio = 0.1
step         = grid − top_ratio − bottom_ratio
```

三个实测值（程序从字体逐档量出，属字体事实；量错一个，整表失效）：

```text
m_cjk   中文最大墨迹 = 字符集墨迹上缘到基线的最大距离 + 基线下最大下探
m_latin 拉丁最大墨迹 = 0–9 a–z A–Z 整字剔除 g/j/p/q/y 后的最大墨迹
dy      中文下探     = 同一份中文实测数据的基线下最大下探
```

表内只存栅格数：

```text
cjk_ink_grids   = m_cjk / grid
latin_ink_grids = m_latin / grid
dy_cjk_grids    = dy / grid

trim_grids       = size / grid − cjk_ink_grids
trim_grids_latin = cjk_ink_grids − latin_ink_grids

h_cjk   = size − step × trim_grids
top     = top_ratio × trim_grids
bottom  = bottom_ratio × trim_grids
h_latin = ceil((h_cjk − trim_grids_latin × grid) / step) × step
```

`trim_grids` 必须为整数；不是整数说明测量或档位有误，不得四舍五入掩盖。`dy_cjk_grids` 与 `trim_grids` 是两套栅格数，不得混用。

`bottom` 就是盒底到文字摆放基线 `B` 的距离：`B = 盒底 − bottom`。

#### 英文 / 数字 / 英数混排盒高

- 三类共用 `h_latin`，`dy = 0`，基线 = 盒底 − bottom。
- `pad = h_latin − (h_cjk − trim_grids_latin × grid)`，只会是 0 / 0.1 / 0.2 / 0.3 / 0.4，不会到 0.5；`pad` 只作补齐量记录，计算仍用 `h_latin` 的 ceil 公式。
- 六档 `trim_grids_latin = 2 / 4 / 5 / 7 / 10 / 18`；`h_latin = 10.0 / 12.5 / 15.5 / 22.0 / 31.0 / 56.0`。
- 2026-11-21 后续修订：英文/数字不再走 `trim_grids_latin`，改用文末「英文/数字盒高与数字墨迹参数」的 `m_latin / m_digit` 公式；上面保留为历史记录。

#### 两个最大墨迹与 dy 的口径

| 值        | 字符集        | 剔除                 | 口径                                             |
| --------- | ------------- | -------------------- | ------------------------------------------------ |
| `m_cjk`   | 全量程序汉字  | 无                   | `alpha > 96`；上缘最大距离 + 基线下最大下探      |
| `m_latin` | `0–9 a–z A–Z` | 整字剔除 `g/j/p/q/y` | `alpha > 96`；剔除后的最大墨迹（上缘；下探为 0） |
| `dy`      | 同中文        | 无                   | `alpha > 96`；基线下最大下探                     |

六档基线（12/16/20/28/40/72）：

```text
cjk_ink_grids   = 14 / 19 / 24 / 34 / 48 / 86
latin_ink_grids = 12 / 15 / 19 / 27 / 38 / 68
dy_cjk_grids    = 1 / 2 / 2 / 3 / 4 / 8
trim_grids      = 1 / 1 / 1 / 1 / 2 / 4
```

读数 10 档（hero 56/48/44/40/36，real 36/32/28/28/24）：

```text
cjk_ink_grids   = 67 / 57 / 53 / 48 / 43 | 43 / 39 / 34 / 34 / 29
latin_ink_grids = 53 / 45 / 42 / 38 / 34 | 34 / 30 / 27 / 27 / 23
dy_cjk_grids    = 5 / 4 / 4 / 4 / 3 | 3 / 4 / 3 / 3 / 3
trim_grids      = 3 / 3 / 2 / 2 / 2 | 2 / 1 / 1 / 1 / 1
```

- 字重 regular；125% DPI，`grid = 0.8px`；不用 ascender，不用 bbox，不用淡边。
- `m_cjk`、`m_latin` 必须整除 `grid`；出现小数说明测量口径有误，不得四舍五入。
- 中位只作参照，不参与 trim。

#### 读数横向跌落

- 高度档先定基准：`clock_metrics` 按页面高选 hero / real。
- 横向只从表内取档：`≤ base` 且 `≥ readout_size_min`（24），按降序取第一个 `text_width(size) ≤ 可用宽` 的档。
- 左右列各自计算：左列扣「第 N 天」宽 + 12，右列扣同一宽度；允许左右不同档。
- 行高仍按基准档的 `h_latin` 算，跌落只改字号，不改页面栈。
- 不连续缩放；`hero_fit_scale` 退役。

#### 时钟页头中线对齐

- 内容高 = `max(日期 15.5, 农历块 26.0/11.5)`；`center_y = 内容顶 + 内容高 / 2`。
- 日期盒：`top = center_y − 15.5/2`，`bottom = center_y + 15.5/2`；字底仍贴自己盒底。
- 农历块：`top = center_y − b2_h/2`，`bottom = center_y + b2_h/2`；两行时第二行盒底 = 块底，第一行向上 11.5 + 3。
- 一行时日期更高，日期盒不动，农历块上下各让 2.0；页头规则线与内容底不变。

#### 第 N 天三内盒

- 外盒高 = `max(h_cjk(section), h_latin(section))`；当前 19.5 与 15.5，取 19.5。
- 外盒底 = 读数数值行盒底；`center_y = 外盒底 − 外盒高 / 2`。
- 第 / 天：CJK 盒 19.5，盒中线对 `center_y`；字用 `top_for_bottom(自身盒底)`。
- N：Digits 盒 15.5，盒中线对 `center_y`；数字用 `draw_bottom(自身盒底)`。
- 三个内盒中心相同；N 盒上下各让 2.0，数字墨迹底相应高 2.0。
- 水平宽度与 2px 间隔不变；N 仍固定三位槽宽。

#### 坞项图标 + 标签

- 每项 = 图标盒 + 3 + 标签盒；没有第三个盒子。
- 图标盒 20×20（矮窗 22×22），标签盒 `h_cjk(meta)` 11.5。
- 整组高 = `20 + 3 + 11.5 = 34.5`；矮窗 `22`。
- 组中线 = 坞项盒中线（= 胶囊区中线）；图标盒底到标签盒顶正好 3。
- 水平分配不变：左右各 10，扣齿轮 52，五项均分。
- 图标盒不是裁切边界：字形超出 20×20 / 22×22 的部分（含淡边、渐隐像素）允许画出，父盒与 `clip_rect` 不得裁掉。
- tooltip 仅矮窗（标签隐藏）显示：与日期 tooltip 同款自绘卡片（pad 8/8、radius 8、card_bg、border_strong、meta 12）；底边 = 坞顶 − 2，水平中心 = 图标盒中心；全高有标签不弹。

#### 退役清单

| 旧实现                                         | 处理                                       |
| ---------------------------------------------- | ------------------------------------------ |
| `text_metrics::TOP_RESERVE` / `BOTTOM_RESERVE` | 删除，改查表                               |
| `text_metrics::height = font.size + 0.5`       | 改查表                                     |
| `text_ink::measure` 的 `字号 + 0.3 + 0.2`      | 改查表                                     |
| `text_ink::top_for_bottom` 的 `bottom − 0.2`   | 改查表 `bottom`                            |
| `clock.rs` 的 `+ 0.5_f32` / `+ 0.2`            | 改查表                                     |
| `rate_strip::height` 的 `+ 0.5`                | 改查表                                     |
| `digits.rs` 的 `+ 0.5`                         | 改查表                                     |
| `toast.rs` 的 `font.size + 0.5`                | 改查表                                     |
| `clock_metrics` 读数断点 56/48/44/40/36        | 作为 `readout_*` 档案进表，不再散在 layout |

#### 实施步骤

1. 新增 `font_profile` 数据与解析模块，启动时按当前字体组合选表，查不到直接报错。
2. 改 `text_metrics`、`text_ink` 两个底层入口，删除旧常量。
3. 逐页替换 `+0.5` / `+0.2`，加单测并跑编译。
4. 补读数断点的档案条目，确认 `readout_*` 也走同一公式。
5. 跑 6 档 × 3 窗口截图、探针矩阵、`ci.ps1`。
6. 同步 AGENTS / w.study / UI 术语表 / 标注图；历史记录不改。

#### 检验

- 单测：每档 `h_cjk = size − step × trim_grids`；`trim_grids = size / grid − cjk_ink_grids` 为整数；`h_latin` 落在 0.5 网格；`P + dy = B`；`readout_fit_size` 只选表内档且取最大可装档。
- 探针：`ACCELWORLD_TEXT_MATRIX=1` + 全量汉字与 `0–9 a–z A–Z` 两组 + `SIZES=12,16,20,28,40,72`，`t96` 取上缘、`a96` 取下探；中文 `m_cjk = 上缘 + 下探`，拉丁剔除 `g/j/p/q/y` 后取上缘。
- 截图：520×420 / 974×678 / 1200×820，六页逐页走查。
- 静态门：`rg` 确认代码不再出现 `TOP_RESERVE`、`BOTTOM_RESERVE`、`font.size + 0.5`、`bottom − 0.2`。
- CI：`cargo fmt --check`、clippy `-D warnings`、`cargo test --workspace`、`ci.ps1` ALL_GREEN。

#### 风险

- 读数动态字号不在六档：作为独立档案进表，不硬编码。
- 换字体未测表：启动报错，不回退错表。
- 40/72 的盒高落在 39 / 70，不是 .5：由 `trim_grids` 决定，不强行改留空。
- 旧文档数值：只改现行文档，`m.milestone.md` 等历史记录保持原样。

## 附录 PL024：表盘 320 母版等比缩放与窗口尺寸（2026-11-16 立项，2026-11-17 收口）

#### 目标

- 表盘以 320 为设计母版，盘内所有内容按 `dial_d / 320` 严格等比。
- 指针不再用 `outer_r × 系数`，改为 320 下的固定长度再乘 scale。
- 光晕参数同样按 scale 传入，shader 结构不变。
- AM/PM 胶囊保持固定尺寸，不参与缩放。

#### 母版数据（320）

```text
设计盘径      320
金圈厚度      10
可见盘径      300
outer_r       150

刻度：60 格；长刻度 14/2，短刻度 6/1，端点补点 0.6
      刻度光晕环 164，衰减 1.6
数字：12/3/6/9，字号 20，半径 116，墨迹中线对齐，底光 bloom 12
指针：时针 60 / 尾 12 / 宽 5
      分针 90 / 尾 10 / 宽 3
      秒针 110 / 尾 16 / 宽 1.2 / 端点圆 1.6
      黄针 100 / 尾 14 / 宽 3.2
      中心毂 4
金圈：厚度 max(progress × 10, 0.8)，bloom 7
胶囊：52 × 22，圆角 11，字号 12，距盘 20（不缩放）
```

#### 缩放规则

```text
scale = dial_d / 320
```

盘内所有长度、字号、线宽、尾长、bloom、光晕衰减乘 `scale`；胶囊尺寸与距盘固定，中心偏移用：

```text
dx = 150 × scale + 10 × scale + 20 + 26
```

#### 文字例外

盘内数字不建文字盒，不走 `font_profile` 的盒高与 dy：

```text
字号 = 20 × scale
dy   = 0
对齐 = 实际墨迹 bbox 中线对极坐标落点
```

需在 AGENTS 补一条“盘内数字属图形刻度”的例外；`center_from_galley` 增加不查表的路径。

#### 光晕参数化

`TICKS_FS` 增加：

```glsl
uniform float u_glow;
a = exp(-round / u_glow) * 0.38;
```

CPU 传 `u_glow = 1.6 × scale`；金圈 bloom 7、数字底光 12 同样乘 scale；shader 其余结构不变。

#### 实施步骤

1. `ui.json` 增盘内母版 token（设计盘径、刻度、数字、指针、金圈、bloom）。
2. `draw_dial` 统一取 `scale`，删除指针系数写法，全部改为固定值 × scale。
3. `draw_ring` 厚度与 bloom 乘 scale。
4. `ring_glow` 刻度 shader 增加 `u_glow`，CPU 按 scale 传入。
5. 盘内数字改墨迹中线路径，不查表；AGENTS 记例外。
6. 单测 + 截图 + `ci.ps1`；文档同步。

#### 检验

- 纯函数：`scale = dial_d / 320`；320 下四针长度恰为 60 / 90 / 110 / 100。
- 比例：任意盘径下 `刻度长 / 盘径`、`指针长 / 盘径`、`字号 / 盘径` 恒定。
- 光晕：`u_glow = 1.6 × scale`；金圈与数字底光 bloom 同步缩放。
- 截图：320 / 366 / 498 / 137 四档，检查刻度、数字、指针、金圈、光晕。
- 静态门：`rg` 盘内不再出现 `0.48/0.72/0.84/0.80` 与未乘 scale 的固定值。

#### 执行记录（2026-11-16）

- 母版数据全部入 `ui.json`；四针固定 60 / 90 / 110 / 100。
- 小数 token 直写：core 恢复 `ui_nested_f64`，theme 新增 `layout_f64`；刻度帽 0.6、衰减 1.6、秒针宽 1.2、黄针宽 3.2、端点 1.6、金圈下限 0.8 不再走 `_x10`。
- `draw_dial` 统一 `scale = dial_d / 320`；刻度、数字、四针、金圈、尾长、端点、光晕全部乘 scale；删除指针系数写法。
- `TICKS_FS` 增 `u_glow`，CPU 传 `1.6 × scale`；金圈 bloom 7×scale、数字底光 12×scale。
- 盘内数字改 `top_for_ink_center`：不查 `font_profile`、不建盒、按实际墨迹中线。
- 截图：320 / 366 / 498 / 137 四档通过；`ci.ps1` ALL_GREEN（93 app + 1 bin + 117 core）。

#### 风险

- 137 盘径时 scale ≈ 0.428：数字 8.56px、短刻度宽 0.43px，会明显变细；是否切紧凑盘另议。
- 小数线宽依赖抗锯齿，严格等比即接受淡边，不做像素吸附。
- 胶囊固定，接近小盘时相对更大，属已定案。

#### 后续：窗口尺寸与启动兜底（2026-11-16 追加，已实施）

- 默认窗口 `960 × 720`（4:3）；最小窗口 `560 × 420`（4:3，高度 420 不动）。
- 删除最大尺寸：`ui.json window_max_width/window_max_height`、`theme::window_max_size()`、`with_max_inner_size`、`clamp_geometry_to_monitor` 的 `max` 参数。
- 启动第一帧判断一次：
  - 启动宽 > 屏幕可用宽，或启动高 > 屏幕可用高 → 整个窗口直接用 `560 × 420`。
  - 不压到屏幕宽、不压到屏幕高、不按 4:3 缩放、不缩放 UI。
- 启动之后不再限制；用户拉超屏幕不管。
- 位置仍只做“夹进可见区”，不做尺寸重排。
- `clamp_window_once` 的最小值改读 `560 × 420`，不再写死 `520 × 420`。
- 文档连带：README、`u.UI_GLOSSARY`、`u.UI_MAP`、`w.study`；520×420 相关说明改 560×420。

执行记录（2026-11-16）：

- `base.json`：`window_height 640→720`、`window_min_width 520→560`。
- `ui.json` 删除 `window_max_*`；`theme::window_max_size` 删除；`with_max_inner_size` 删除。
- `clamp_geometry_to_monitor(saved, monitor, min)`：`w/h` 取启动值并钳最小；任一方向超屏幕可用值（屏宽−48 / 屏高−110）→ 整个窗口取 `560×420`；不再按屏幕压宽高。
- 单测覆盖：超宽、超高、正常存档、位置夹取；`ci.ps1` ALL_GREEN。

#### 光晕修正（2026-11-16 追加，已实施）

- 原因 1：FS 的 edge 用 `max(abs(uv−0.5))`，等值线是方形；光圈从 0.30 开始淡出，切进光圈内部。
- 原因 2：`paint / paint_dot / paint_ticks` 的 callback rect 直接吃页面 `clip_rect`，超出页面被硬切。
- 修改 1：模式 0（光圈）与模式 2（数字底光）改径向：
  `edge = 1 - smoothstep(0.86, 1.0, length(v_uv - 0.5) * 2.0)`。
- 修改 2：三个光晕改用 `glow_painter(ui)`，clip = `ctx.content_rect()`，不再吃页面 clip；允许画出页头/页面，只有窗口边缘是物理边界。
- 不改 bloom、pad、颜色。

#### 光圈日界过渡（2026-11-17 追加，已实施）

- 最小厚度从 `0.8` 改为 `2 × scale`；最大仍 `10 × scale`。
- 目标厚度：`max(progress × 10, 2) × scale`；删除 `t < 0.01` 的提前返回。
- 用 `animate_value_with_time(1.0s)` 平滑厚度：跨日从 10×scale 落到 2×scale，不再消失。
- CPU 实环与 GPU 光晕共用平滑后的 thickness；颜色仍按 progress 取 spectrum，跨日颜色跳变未做过渡。
- 新增 token：`clock_dial_ring_fade_ms = 1000`。
- AM/PM 胶囊文字激活色改金色 `#E8B544`，胶囊填充仍 AM 橙红 / PM 淡蓝；`half_am/half_pm` 两键保留。

## 附录 PL025：天气网络加固——直连/系统代理双通道与 10 分钟自动重试（2026-11-17 立项/实施）

#### 背景

2026-11-17 用户日志出现高频天气失败：

```text
WARN 天气获取失败: 北京（网络请求失败: error sending request for url (...)
     ；正在显示 11 小时前 的缓存，点刷新重试）
```

同日实测（本机）：

```text
系统代理：已开，127.0.0.1:10808（HTTP CONNECT 可用）
走代理：  同 URL 10 次全部成功，0.8–1.0s
直连：    9 次里 1 次 TCP 连不上（>15s）
          1 次 TLS 3.6s 后 20s 零字节
          1 次 14.5s 才返回 200
          正常时 0.8–3.8s
```

#### 根因

- `api.open-meteo.com` 解析到 OVH 加拿大（51.81.167.44），跨境直连时段性拥塞。
- `rs/Cargo.toml` 的 reqwest 使用 `default-features = false` + `rustls/json`，
  `system-proxy` 特性被关闭；运行环境又无 `HTTP(S)_PROXY`，因此程序永远直连。
- 浏览器走 Windows 系统代理，所以浏览器正常、程序失败。
- `weather_timeout_s = 10` 把跨境抖动直接判为失败；3 次即时重试可能全部落在同一拥塞段。

#### 方案

1. **双通道客户端**：
   - 直连通道显式 `no_proxy()`，永远先试。
   - 系统代理通道：环境变量 `HTTPS_PROXY/ALL_PROXY` 优先，其次 Windows
     `HKCU\...\Internet Settings` 的 `ProxyEnable/ProxyServer`；仅 http/https，
     socks 不启用。
   - 有代理回退时直连只做一次探针（15s 级），失败立即换代理；无代理时直连
     按 `weather_retries` 跑满。
   - 代理通道按 `weather_retries` 重试；两通道都网络失败合并为短错误
     `直连与系统代理均失败`，详情写日志。
2. **超时加固**：新增 `weather_connect_timeout_s = 5`；`weather_timeout_s` 10 → 15。
3. **10 分钟自动重试**：两通道都网络失败后，`interface` 按
   `weather_fail_retry_delay_s = 600` 再发一次 `RefreshWeather { force: false }`；
   失败会继续排下一轮，成功即停。解析类错误不排（换时间不会自愈）。
4. **日志**：每次失败展开 `std::error::Error::source` 链（reqwest Display 只有
   “error sending request for url”，底层超时/连接重置不可见）；两通道失败时
   同时打印直连与代理原因。
5. **测试**：`normalize_proxy` 覆盖纯 host:port / 带 scheme / Windows 分协议串 /
   socks 拒绝；httpmock 覆盖“直连 500 → 代理 200”与“两通道 500 → 合并错误”。

#### 配置（base.json）

```text
weather_timeout_s           15
weather_connect_timeout_s    5
weather_retries              3
weather_retry_delay          1.0
weather_fail_retry_delay_s 600
```

#### 行为矩阵

```text
直连成功                → 用直连，不碰代理
直连失败、有代理、代理成功 → 用代理，日志记直连失败原因
两通道都网络失败          → UI 保留旧值 + 错误角标；600s 后自动重试
解析错误                 → 不换时间重试；日志保留原因链
无系统代理               → 仅直连；失败同样排 600s 自动重试
```

#### 风险与偏移

- Windows 静态 `ProxyServer` 支持；PAC（`AutoConfigURL`）不支持。
- 每次拉取前重读系统代理（URL 变化才重建 client），开关代理无需重启；下一次拉取/10 分钟重试即生效。
- 自动重试以 inflight 去抖合并，手动刷新与定时重试可能同批触发，缓存命中时零网络。
- 代理 URL 只支持 http/https（reqwest 未启用 socks 特性）。

#### 执行记录（2026-11-17）

- 本机启动日志确认探测：`天气启用系统代理回退: http://127.0.0.1:10808`。
- 正常启动：拉取开始 → 3.3s 内 `天气更新完成: 北京`（直连成功，未触发代理）。
- 临时把 `weather_fail_retry_delay_s` 改 5s、base 指向不可达地址验证失败链：
  - 直连失败日志带 `client error (Connect) <- tcp connect error <- ... (os error 10061)`；
  - 代理 3 次均失败，合并为“直连与系统代理均失败”；
  - 5s 后重新出现“天气拉取开始”，自动重试环成立。
- 验证后已恢复 `600s` 与 `https://api.open-meteo.com`。

## 附录 PL026：数字族平替 Barlow Medium（2026-11-17 用户定案/实施）

#### 决策

- 数字族从 Bahnschrift（Windows 系统字体）换为 **Barlow Medium**（SIL OFL 1.1），编译期内嵌，跨机一致。
- 不动 `font_profile` 任何数值/公式（用户明确：其余方程参数不要动）。

#### 只读测算（125% DPI）

- 运行时探针：MiSans regular 72 号 `t96=-54.40px` = 68 grids；表内 `latin_ink_grids` 是 **MiSans 拉丁**，不是 Bahnschrift。
- 数字最大 advance：Bahnschrift 0.5688 em vs Barlow Medium 0.5700 em（+0.21%）；72 号槽宽 40.95 → 41.04（+0.09px）。
- 数字墨迹顶：72 号 52.00 → 约 51.19（-0.81px）；40 及以下 ≤0.36px。
- `dy_digit=0` / `dy_latin=0` 继续适用；`dy_cjk` 仍 MiSans；`h_latin` 10.0 / 12.5 / 15.5 / 22.0 / 31.0 / 56.0 不变。
- 数字基线下探约 -0.53px → -0.72px @72，允许画出盒底，不裁切。

#### 实施

- 资产：`rs/assets/fonts/Barlow-Medium.ttf` + `Barlow-OFL.txt`。
- `window.rs`：`BARLOW_MEDIUM` 编译期内嵌；`install_digit_family` 命中 Barlow Medium 时走内嵌，其他 token 保留系统加载回退。
- `ui.json`：`font_family_digits = "Barlow Medium"`；`font_profile` 数值与 `active` 键未改。
- 设置 → 关于：`MiSans / Barlow Medium（OFL）`；资产 README、UI 术语表、标注图同步。

#### 验证

- 构建通过；启动日志 `数字族字体加载: Barlow Medium（内嵌，OFL 1.1）`。
- 960×720 截图六页：时钟 / 倒计时 / 世界 / 天气 / 闹钟 / 设置无溢出；设置字体行不与标签重叠。
- 未跑全量回归（用户要求不复测）。

#### 风险

- Barlow Medium 为 500 字重，视觉比 Bahnschrift 默认略重；数字顶低约 0.8px @72。
- `font_profile.active` 键名 `misans_bahnschrift` 保留为历史标识（数值不变，改名不影响行为）。

## 附录 PL027：天气代理设置与冷启动缓存首屏（2026-11-20 立项/实施）

#### 目标

1. 设置页新增「网络」：**使用代理服务器**开关 + **代理服务器**地址输入。
2. 开关打开 = 现有方案（直连优先，失败走代理）；关闭 = 仅直连。
3. 天气不参与启动关键路径：冷启动先显示磁盘缓存天气，首帧后异步拉取更新。

#### 设置口径

```text
默认            开关 ON，地址空 → 跟随系统代理
开关 ON + 地址   只用该地址（host:port、http://、https:// 均可，socks 不支持）
开关 OFF         清除代理通道，只走直连；地址仍保存但不生效
修改时机         下一次拉取生效，无需重启（WeatherClient::set_proxy_policy）
```

- 配置落盘：`user_config.json` 新增 `weather_use_proxy` / `weather_proxy`。
- 默认值：`base.json` 新增 `default_weather_use_proxy = 1`、`default_weather_proxy = ""`。
- 总线：`FrontendCommand::SetWeatherProxy { enabled, server }`；落盘结果回 `ConfigSaved`。
- UI：设置 → 网络 → 开关 + 字段；字段失焦或 Enter 保存；空地址占位「留空=跟随系统代理」。
- 代理地址非法：清空代理通道、仅直连并记 WARN，不阻塞天气主流程。

#### 代理行为矩阵

```text
开关 OFF                         → 直连
开关 ON + 地址空                 → 直连；失败 → 系统代理
开关 ON + 地址非空               → 直连；失败 → 指定代理
两通道网络失败                   → 保留旧值；interface 排 10 分钟自动重试
代理地址非法                     → 仅直连 + WARN
```

有代理通道时直连只做一次 15s 级探针；无代理时直连按 `weather_retries` 跑满（PL025 定案不变）。

#### 冷启动首屏

- `WeatherClient::cached_by_city`：只读 `weather_cache/` 磁盘快照，不发网络。
- `AppInterface::get_cached_weather`：供装配期同步读取。
- `fill_startup_snapshot`：把 `last_city` 的磁盘缓存写入 `state.weather`，首帧天气页直接有数据。
- 删除 `create_app` 中启动期 `bus.send(RefreshWeather)`；`AppHandle` 增 `startup_weather_sent`，在首帧 `ui` 末尾发一次 `RefreshWeather { force: false }`。
- 首拉晚于首帧门控，不占启动关键路径；缓存缺失时首帧天气页仍为空，等首拉。
- 首拉失败沿用 PL025 的 `StaleServed`/`WeatherFailed`；已上屏缓存不被清空。

#### 文件

```text
settings.rs        UserConfig 增 weather_use_proxy/weather_proxy + lenient 装载
base.json          default_weather_use_proxy / default_weather_proxy
types.rs           UiPreferences 两字段 + SetWeatherProxy 命令
interface.rs       set_weather_proxy / get_cached_weather / 命令分发
weather.rs         WeatherProxyPolicy / set_proxy_policy / refresh_proxy / cached_by_city
pages/settings.rs  网络分区 + switch_row + 代理字段
window.rs          fill_startup_snapshot 缓存 + 首帧后异步首拉
```

#### 验证

- 单测：设置默认/脏值、`SetWeatherProxy` 落盘与偏好快照、代理开关控制通道、磁盘缓存快照。
- 设置页 960×720 截图：网络分区与字段可见、无溢出。
- 运行日志顺序：`首帧门控显示` 在 `天气拉取开始` 之前（首拉不占启动）。
- 关闭开关后仅直连；打开且填地址后下一次拉取走指定代理（由策略单测 + 命令落盘覆盖）。
- 发布前跑 `cargo test --workspace` / `ci.ps1`（本轮按用户要求只做定向构建与目测）。

#### 执行记录（2026-11-20）

- `cargo test -p accel-core` 122 通过；`cargo test --workspace` 94 app + 1 bin + 122 core 通过；`clippy -D warnings` 通过。
- 960×720 设置页截图：网络分区（开关 ON + 代理字段占位）可见，无溢出/重叠。
- 正常启动日志：`23:58:32.991 天气首屏缓存（131s 前）` → `23:58:33.417 首帧门控` → `23:58:33.424 天气拉取开始`（缓存先上屏，首拉晚于首帧）。
- 冷启动回归（清空 `weather_cache/` 3 次）：首帧 194–224ms，天气更新 0.9 / 3.0 / 4.7s，均无 `天气获取失败`、无代理告警。
- 有缓存冷启动：缓存 22s → 首帧 197ms → 首拉后 6.8s 更新，无失败。
- 测试配置 `weather_use_proxy=false`：启动日志 `天气代理已关闭或不可用，天气改为仅直连`，随后天气直连更新成功。
- 当前程序 PID 6132，天气已更新；本轮未提交。
- 同批日志时间戳/文件滚动改本地时区（`ChronoLocal` + `LocalDailyWriter`），随 0.6.6.2 提交。

## 附录 PL028：世界时钟 hero、滚动组件与城市搜索缓存（2026-11-21 立项/实施）

#### 目标

1. 世界时钟改为与倒计时一致的「固定 hero → 可滚动列表 → 固定底部添加区」。
2. 抽取倒计时的滚动套件为公共组件，世界时钟复用，不再复制 `draw_list_scroll`。
3. 退役“设为基准”/`base_timezone`/`last_timezone`，改为用户 pin 一个城市作为 hero。
4. 城市输入支持现有 50 城 + 任意城市 geocoding；中文、英文、拼音搜索；结果落盘 SQLite，下次不再请求 geocoding。

#### 布局（照抄倒计时）

```text
[固定 hero]                          —— 不参与滚动
[可滚动城市列表]                     —— 只列 hero 之外的城市
[固定底部：添加/选择城市]             —— footer_bottom = 20px
```

- 页脚高度/间距直接用倒计时同款：`footer_gap = 10`、`footer_bottom = 20`。
- 20px 指底部添加区内容底边 → 抽屉底边，不是列表与页脚间距。
- hero 与列表之间沿用倒计时的固定头边界，不额外加 20px。

#### Hero

两行，24 小时制：

```text
城市名                         HH:MM:SS   ← 大号 digits
2026-11-21 周五                +8 时区     ← 日期带周几 + UTC 偏移
```

- 第一行：城市名（semibold）+ 时间（hero digits，大号）。
- 第二行：该城市本地日期（带“周五”式周几）+ 时区偏移。
- 时区文案：整点偏移 `+8 时区` / `-7 时区`；半小时等非整点用 `+5:30 时区`。
- hero 每 tick 更新；时区按 `chrono-tz` 当前 UTC 偏移计算（含夏令时）。
- hero 不参与滚动。

#### Pin / 删除

- 城市行 hover 才显示 pin 图标；pin 在删除图标左侧，先 pin 后删除。
- 点击 pin：该城市成为新 hero，带过渡动效；原 hero 回到下方列表，新 hero 从列表移除（不重复）。
- **hero 不能直接删除**；必须先 pin 另一个城市，再删除旧 hero。
- 删除仍走现有的 Trash 两步确认；hero 行的删除按钮禁用/隐藏，直到有新 pin。
- 持久化：`world_hero_city`（城市名，避免同 tz 多城身份丢失）。

#### 基准退役

- 删除世界页“点击设为基准”交互与“基准”badge。
- 删除 `SetBaseTimezone`、`base_timezone`、`UiPreferences.last_timezone` 与 `default_timezone` 使用。
- 旧配置中的 `last_timezone` 忽略；首次升级可用 `world_cities::name_of_tz` 映射为 `world_hero_city` 候选，否则取 `world_pins` 第一项。
- 新增 `world_hero_city` 配置键；默认 `world_pins` 第一项。

#### 滚动组件

新增 `widgets/list_scroll.rs`：

```text
ListScrollState {
    last_offset: Option<f32>,
    blink_until: f64,
    override_offset: Option<f32>,
}

show_list_scroll(
    ui,
    rect,
    id_salt,       // countdown_list / world_list
    probe_tag,     // [LAYOUT_COUNTDOWN_LIST] / [LAYOUT_WORLD_LIST]
    state,
    add_contents,
)
```

- 组件负责 `apply_style`、`ScrollArea`、隐藏原生滑杆、上下渐隐、上下金色三角、右侧金色浮钮、拖拽回写 offset。
- 倒计时用原 `id_salt` 保持滚动位置；世界页用 `world_list`。
- `scroll_kit.rs` 只保留渐隐/三角的纯绘制原语，不复制业务状态。
- 倒计时现有 `scroll_last_offset`/`scroll_blink_until`/`scroll_override` 收敛进 `ListScrollState`。

#### 城市输入与缓存

底部下拉替换为**搜索输入**：

```text
本地 50 城：中文名 / 英文别名 / 拼音 / 拼音首字母 直接过滤
新输入：Open-Meteo Geocoding API
        https://geocoding-api.open-meteo.com/v1/search
        name=...&count=8&language=zh&format=json
        返回 name / lat / lon / timezone
```

- 50 城不请求 geocoding；本地表命中即用。
- 新输入走 geocoding，拿到候选列表；用户选择后才加入世界时钟。
- 结果缓存到 SQLite：下次相同查询/城市不再请求 API。
- 支持中文、英文、拼音；geocoding 结果补英文名/拼音（拼音由本地库生成），供后续搜索。
- 多个结果必须给候选列表（名称/国家/一级行政区/时区），用户点选；不自动取第一个。
- 缓存目录：exe 同目录 `world_cache.sqlite`（与 `weather_cache/` 同级）。
- SQLite 方案：`rusqlite` + `bundled`（不依赖系统 sqlite3）；拼音用 `pinyin` crate。
- 表结构草案：

```sql
geo_cache(query TEXT PRIMARY KEY, fetched_at INTEGER);
geo_result(query TEXT, rank INTEGER, name TEXT, name_en TEXT, pinyin TEXT,
           country TEXT, admin1 TEXT, lat REAL, lon REAL, tz TEXT,
           PRIMARY KEY(query, rank));
custom_city(name TEXT PRIMARY KEY, tz TEXT, lat REAL, lon REAL,
            source TEXT, created_at INTEGER);
```

- `world_pins` 仍保存城市名；内置 50 城查本地表，自定义城市查 `custom_city`。
- 删除自定义城市只删 pin/自定义记录，保留 geocode 缓存；缓存暂不设 TTL（城市时区极少变化，后续可加清理）。
- 网络失败/无结果：显示“未找到/无法解析”，不影响已有列表；不阻塞页面渲染。

#### 文件

```text
pages/world.rs        hero + pin + 搜索 footer + 列表
pages/countdown.rs    scroll 状态收敛到 ListScrollState
widgets/list_scroll.rs 新公共滚动组件
widgets/scroll_kit.rs  保留纯视觉原语
data/world_cities.rs  50 城英文/拼音别名（或启动生成）
core/settings.rs      world_hero_city；last_timezone 退役
core/types.rs         UI 偏好字段调整
core/interface.rs     SetBaseTimezone 退役；自定义城市/hero 写入
app/bus.rs            world 状态字段
Cargo.toml            rusqlite(bundled) / pinyin
```

#### 待实施步骤

1. 抽 `ListScrollState`/`show_list_scroll`，倒计时迁移，截图确认滚动行为不变。
2. 世界页改固定 hero + 列表 + 底部搜索；退役基准；hero pin/删除守卫。
3. 50 城搜索索引（中文/英文/拼音/首字母）与底部候选列表。
4. SQLite 缓存层 + Open-Meteo geocoding + 自定义城市持久化。
5. 文档同步与六页截图/交互目测。

#### 验收

- 世界页布局与倒计时同构：hero 固定、列表独立滚动、底部添加区固定、内容底边 20px。
- hero 两行、大号 24h、日期带周几、`+8 时区`式偏移。
- hover 行出现 pin（删除左侧）；pin 替换 hero 有动效；hero 不能无替代删除。
- 50 城中文/英文/拼音搜索命中，不触发 geocoding；任意城市 geocoding 后有候选、可选、落库；重启后不再请求。
- 未提交代码前不改版本；实施完成再按规则 bump。

#### 状态

- 2026-11-21：已实施；95 app + 1 bin + 129 core 通过，clippy 通过；世界页 960×720 截图通过；实际 geocoding 苏州 1.01s 成功并落 SQLite。
- 未提交；版本待按提交规则 bump。

## 附录：英文/数字盒高与数字墨迹参数（2026-11-21 定案）

- 新增 `digit_ink_grids`，每档独立实测数字 `0–9` 最大墨迹；`m_digit = digit_ink_grids × grid`。
- 英文：`m_latin = latin_ink_grids × grid`；数字：`m_digit`。两者共用公式，不再使用 `trim_grids_latin` / `h_latin` 旧推导。
- 盒高：`raw = m + 0.2 + 0.1`；`h = ceil(raw / step) × step`；`pad = h − raw`。
- 白边：基础下 `0.1`、上 `0.2`；`pad` 按 0.1px 单位 `u = round(pad / 0.1)`，`top_extra = floor(u / 2) × 0.1`，`bottom_extra = pad − top_extra`；`bottom_class = 0.1 + bottom_extra`。
- 分配结果：`0.1 → 下`、`0.2/0.4 → 上下均分`、`0.3 → 上 0.1 / 下 0.2`。
- 中文不套固定白边，保持 `trim_grids` 缩放与 `dy_cjk`；英文/数字 `dy = 0`。
- 实测 16px：数字 0–9 最大墨迹 `11.2`；旧 `h_latin` 数字盒 `12.5`，新 `h_digit = 11.5`、`bottom = 0.1`。
- 影响：`font_profile` 新增 `h_digit / bottom_latin / bottom_digit`；`text_metrics`、`text_ink` 按 `Latin / Digits / Mixed` 分开取盒高与下空白。

### 倒计时卡片 / Hero / 抽屉后续修订（2026-11-21）

- 倒计时卡片改三列：第一列名称 + 日期定卡高；第二列剩余（section 20）盒中心对卡中线；第三列垃圾桶 14×14，右边距 14。卡高 = `2×card_pad_y + 名称 15.5 + card_line_gap 5 + 日期 9.5 = 50.0`。
- 新增 `card_trash_gap=10`（时间列 ↔ 垃圾桶）；删除 `countdown_time_reserve`，时间列右缘 = `卡右 − card_pad_x − card_icon_size − card_trash_gap`。
- Hero 剩余拆四盒：还剩 / 天数 / 天 / 时间；盒中线对齐；还剩与天盒内字墨中心；天数/时间 Barlow title。移除宽度不足缩放。
- Hero 到期日拆 `到期日：`（MiSans）+ 数字（Barlow meta 固定槽宽），两段各自中线；卡片日期也改固定槽宽。
- 日期 `-` 槽宽前后各 1px；`11/00` 同宽。
- 抽屉固定 `drawer_width_fixed=350`；窗口 <760 仍全宽左扩。
- Hero 四盒间距统一 `hero_box_gap=6`；Hero 日历图标改 16×16 图标盒（`hero_icon_size`），删除 24 命中盒；节日项/CTA 点击区就是文字盒，删除 `-2/+4` 与 `expand(0,6)` 命中扩展；节日标签/项目间距/下划线高度与偏移全部 token 化；页脚字段最小宽 80 删除。
- 世界卡第二行删除无效 `card_middle_gap`（左右各加/减在取中点时抵消）；`card_icon_gap` 由 6 改 10；时间 + 偏移组水平中线对卡片中线（`rect.center().x`），与第一行中文+英文整体居中同一条中线。
- 世界页搜索按钮与倒计时“添加”按钮同尺寸：`button_width=88`、右对齐。
- 搜索候选弹层距页脚改 `search_popup_footer_gap=10`；整体不透明度 `search_popup_opacity=0.9`。
- 搜索弹层改为锚定“添加城市”标签盒顶上方 5px；每条两行（中文城市名 + 英文城市名），单条/两条按内容定高，超过两条固定两条高并显示滑杆；新增 `search_popup_pad_x/pad_y/text_gap/item_gap`，删除 `search_popup_row_h/margin/max_h`。
- 搜索弹层第二行改 `英文名 · 国家 · 大陆 · 偏移`：英文名走 zh/en 双 geocoding 按坐标匹配，`WorldCityEntry` 新增 `country_code`；内置 50 城补国家代码；新增 `continents.json`（ISO2→中文大陆，约 190 项）；时区偏移复用 `tz_offset_value`（+8/-7/+5:30）；旧缓存（缺 `country_code` 或 `name_en==pinyin`）自动刷新，网络失败回退旧缓存。
- 搜索筛选：`feature_code` 仅保留 `PPL*`，排除 `PPLX/PPLL/PPLS/PPLF/PPLH/PPLQ/PPLW/PPLR/PPLA3/PPLA4`；人口阈值 `base.world_search_min_population=50000`；第二行改 `大陆 · 国家 · admin1 · 偏移 · 人口`；内置 50 城补 `admin1/population`；缓存加 `feature_code/population` 列，旧缓存自动刷新。
- 第二行 `·` 左右改为浮动间距 `search_popup_sep_gap=5`；整行超出盒子宽时按 1px 递减到 0。
- 弹层第一行中文城市名后 10px 显示英文名（`search_popup_name_gap=10`，meta 12，底对齐；放不下省略）。
- 世界城市表扩到 291 城（12 中国 + 279 境外，日韩 50）：境外只用本地表，国内表外城市走 Open-Meteo geocoding + 拼音英文名；第二行人口改 `N 万`（A 方案），配合 `·` 间距递减全部 ≤286；旧 `custom_city` 迁移（本地表覆盖、国内补国家代码/拼音）；`font_profile::box_from_ink` 加 1e-4 epsilon 修复 f32 假进位（36 档 27.5→28）。
- 城市主数据全量进 SQLite：`city` 表 291 行（启动 JSON seed → SQLite → 内存快照），`local_matches`/`entry_by_name` 读快照；删除 `english_of` 旧 50 城映射；弹窗第一/第二行盒间距 10px（`search_popup_text_gap=10`）。
- 城市主表改为预置 SQLite：新增 `rs/assets/world_cache.sqlite`（291 城，空缓存/自定义），删除 `world_cities.json` 与 `english_of`；启动文件不存在写出预置库、旧库 `city` 行数不符则重建 `city` 表；`Interface` 先加载城市快照再读配置，IANA 迁移走 SQLite 快照。
- 弹层条目改整行盒：Frame 内边距 0，`row_h = item_h + 2×pad_y`，hover 覆盖整条（左右到卡片边、上下含 `pad_y`）；第一行右端显示当地时间（Barlow body 16，右对齐），英文名不得压时间；弹窗高度 = 行高（含 `pad_y`）。
- 当地时间左侧 5px 增加昨天/今天/明天（`search_popup_day_gap=5`，meta 12）；第一行右组 `日期标签 + 5px + 时间` 整体右对齐。

## 附录 PL029：天气联动世界 hero、三列首块与自动刷新（2026-11-22 立项/实施）

#### 目标

1. 删除天气页城市选择与手动刷新；天气城市 = 世界页 hero。
2. 默认天气城市上海，但启动读到 hero 后立即替换并强制拉取；hero 变更即切城拉取。
3. 程序打开期间每 30 分钟自动刷新；失败仍按 10 分钟自动重试。
4. 首块三列、指标三列、24 小时折线（每小时圆点，3 小时温度标注）、七日范围条；删除数据来源行。
5. 全部尺寸 token 化、盒高按字体盒公式计算，删除 44/68/12 等硬编码列宽。

#### 数据流

```text
world_hero_city → 天气城市（last_city 为持久化镜像，默认上海）
        ↓
world_cache.sqlite city 表 / custom_city → (lat, lon)
        ↓
WeatherClient::fetch_by_city(city, lat, lon, force)
        ↓
weather_cache/<城市>.json + UiState.weather
```

- `Interface::with_config_path`：启动期把 `last_city` 对齐 hero（无 hero 时保留上海兜底）。
- `set_world_hero` / `add_world_city_entry` / `add_world_city`：hero 变化时同步 `last_city` 落盘。
- `window::weather_tick`：首帧后绑定 hero；首次 force=true；hero 变化重置 30 分钟节拍；每 `weather_auto_refresh_s=1800` 秒 force=true。
- 删除 `SetWeatherCity` / `get_city_names` / `data::cities` / `rs/data/cities.json`；天气层只接收坐标。

#### 首块（三列均分，无列内边距）

```text
左列（水平居中）        中列（水平居中）        右列（水平居中）
上海                  15.0°                   [36px 图标盒，垂直居中整块]
Shanghai              晴朗无云
```

- 第一行：城市 title 28（MiSans Medium）、温度 title 28（Barlow）；第二行：英文名 body 16（Barlow）、描述 body 16（MiSans）。
- 三列等宽、无列内边距；三列内容全部在本列水平居中，不再左/右贴边。
- 行间距 `weather_row_gap=5`；第一行高 = 第一列城市 CJK 盒 27.5，第二行高 = 第二列描述 CJK 盒 15.5；块高 = 2×`hero_pad_y` + 27.5 + 5 + 15.5 = 68；图标与数字盒不参与定高。
- 温度数字盒高 19.5，盒底对齐第一行盒底；英文名盒高 12.5，盒底对齐第二行盒底。
- 顶部距页头 20px（`drawer_content_pad_top` 10 + 补 10），块间距 `page_box_gap=20`；图标盒 36，图标墨迹中心 = 右列中线 + 块中线。
- 长城市名/英文名按列宽省略，不压相邻列。

#### 指标块

- 体感 / 湿度 / 风力三列均分；标签与数值全部在本列水平居中（不再左/中/右贴边）。
- 标签 meta 12（MiSans）；数值 body 16（Barlow，含 `°C` / `%` / `km/h` 单位）。
- 块高 = 标签行 + 5 + 数值行。

#### 温度折线

- 删除“逐小时”标题与“现在”竖线/文字；24 点直线折线，每小时圆点（`weather_point_radius`）。
- 温度标注仅 3/6/9/12/15/18/21（首尾不标），圆点上方 `weather_point_label_gap=5px`，meta 12（Barlow）。
- 图外时间轴保留：按数据点坐标对齐的 4 个 HH:MM，首尾夹在轴内。
- 块高自适应：先算其余块与块间距占用，剩余高度给图表；下限 `weather_plot_min_h` 132 + 时间轴 meta_h，窗口不足时页面滚动。与世界页/倒计时页列表视口同一“填满剩余高度”逻辑。

#### 七日

- 折线块下方 20px；标题“七日天气预测”（与周范围同为 meta 档）+ 周范围 + 7 行。
- 标题文字盒底到第一行 10px（`weather_week_title_gap=10`）。
- 每行：日期定宽盒 → 10px → 图标盒（边长=行高）→ 左空隙 → 范围条 → 右空隙 → 温度定宽盒。
- 日期盒固定 4 数字槽 + 连字符槽，盒内左对齐；温度盒按本周情况动态：负号槽仅本周出现负数才占宽，十位槽仅本周出现两位数才占宽；数字仍按 0–9 最大 cell 定宽；°/ 固定；盒内右对齐。
- 扣掉日期/10px/图标盒/温度盒后，剩余宽度按 `1:8:1` 分给左空隙、范围条、右空隙（`weather_week_bar_gap_ratio` / `weather_week_bar_ratio`）。
- 行高 = max(body 数字文字盒 11.5, 图标 token 12) = 12；行间距 8，行距 20；日期/温度/图标/横线盒中线全部对齐行中线。
- 日期与温度宽度由固定槽位计算，不由 7 天数据最宽值决定；删除 44/68/12 硬编码。
- 范围条高 `weather_week_bar_h=6`、圆角 `weather_week_bar_radius=3`、最小填充 `weather_week_bar_min_fill=4`。
- 每日图标码来自 Open-Meteo daily `weather_code`（`DailyPoint.weather_code`）；旧缓存缺字段自动失效重拉。
- 指标值单位 `°C` / `%` / `km/h` 不再被 0.45 窄槽压字：`digits::slot_w` 对字母与 `°` `%` `/` 按 Barlow 实际 advance 补槽；数字/冒号/句点/空格/连字符规则不变。
- 删除“数据来源 Open-Meteo · 免费接口”行。

#### 刷新节拍

- 删除页头城市下拉、刷新按钮与错误行重试按钮。
- 打开程序：首帧后 force=true 拉取 hero 天气（先上磁盘缓存）。
- 运行期：每 30 分钟 force=true；失败按 `weather_fail_retry_delay_s=600` 自动重试。
- 设置 → 网络仍控制直连/代理；每次拉取前重读。

#### 状态

- 2026-11-22：已实施；app 97 + bin 1 + core 124 通过；960×720 天气页截图（上海/东京）通过；版本 0.6.6.5。

## 附录 A013：全量代码审计报告（第 13 轮，Rust 侧第 9 轮，2026-11-22）

> 范围：`rs/` 双 crate 全部源文件 + `config/static/*.json` + Cargo/CI + 根文档；`.archived/`、`rs/target/`、`.temp/` 排除。
> 基线：A012 修复提交 `a90adbc`（V0.6.2.2）→ HEAD `b7eb4aa`（V0.6.6.5）。
> 方式：只读。core 三路 + app 两路并行全文通读；主会话亲做 A012 回归复核、配置/文档对账与高严重度亲核；E 组 UI 深读经 eframe/egui 0.37 registry 源码确认 P1/P2。未修改业务代码。
> 机器验证（审计时）：`cargo test -p accel-core` 124/124 通过；`cargo test --workspace` 的 app lib 96/97 通过，`platform::hotkey::tests::register_and_poll_roundtrip` 因本机 accel-app（PID 16824）占用 Ctrl+S/Ctrl+Q 失败；关闭运行实例后应恢复。
> 修复验证（2026-11-22）：`pwsh rs/ci.ps1` ALL_GREEN（fmt + clippy `-D warnings` + 全量测试 + core 依赖树）；app 104 + bin 1 + core 130 全过。
> 豁免：观察项经用户复核全部维持观察级；D 类残余 2 条登记永久豁免（见「审计观察项豁免定案清单」2026-11-22 两行）。
> 状态：✅ FIX013.01–17 已修复（2026-11-22，含 10/13 最低成本防御）；✅ FIX013.18–36 已处理（2026-11-23：修复 + 25/29 永久豁免 + 22/26/31 残余永久 + 26/28/31/36 条件豁免）；✅ FIX013.37 收尾完成（ALL_GREEN / 243 测试 / 六帧截图 / 版本 0.6.6.6）；✅ FIX013.38 启动几何预留清理（删除 48/110 尺寸预留与 24/48 位置预留，默认 960×720 直通，V0.6.6.7）。
> 2026-11-23 用户裁决：18/19/20/21/22(过期重开)/23/24/26(搜索)/27/28(隐藏/DDL/FPS)/30(除铃声)/31(名称/trim)/32/33/34/35 修复；25/29 永久豁免；22 非法 created_at/id、26 hero 删除、31 9999 年永久豁免；26 SQLite 失败、28 365×、31 560×420、36 焦点可见性条件豁免；铃声口径（README「预设/自定义铃声」与 `format_sound_button_name`）本轮不动。

### 零、上轮（A012 / FIX012，提交 a90adbc）修复复核清单

| 上轮条目               | 现状              | 证据                                                                                                                                                                |
| ---------------------- | ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| #1 倒计时空草稿红字门  | ✅ 在位           | `pages/countdown.rs:1040-1063` 双空门；`:1131-1140` 红字移出行外                                                                                                    |
| #2 磁盘缓存上限 token  | ✅ 在位           | `core/weather.rs:331-335,788`；`base.json:40`                                                                                                                       |
| #3 闹钟测试时间炸弹    | ⚠️ 在位但测试空转 | `core/alarm.rs:1020` 已改 9999；夹具 `repeat_days=[1]`（`:1017`）使 `is_expired_at` 首行直接返回，9999 未参与过期判定                                               |
| #4 注释失实族          | ⚠️ 部分在位       | toast/slider/chinese_calendar 已订正；`window.rs:1565-1580` 仍「设置浮窗/CentralPanel/外框矩形/侧栏底色」，`main.rs:77`、`theme.rs:186`、`bus.rs:13/53/63` 同类残留 |
| #5 serde derive 死代码 | ✅ 主体在位       | `core/types.rs:264-286` ThemePref 双向锚定；`core/alarm.rs:8` 仅 `Serialize`。同族 `TimeInfo/UiPreferences/UserConfig/CountdownTarget` 未处置（P3-2）               |
| #6 自动禁用幂等        | ✅ 在位           | `core/alarm.rs:513-521`；`core/interface.rs:527-534` 消费                                                                                                           |
| #7 三前置校验双次 load | ✅ 维持已登记接受 | `core/interface.rs:790/810/821/840/853` 前置 + 方法内 load                                                                                                          |
| #8 holidays 超界提醒   | ⚠️ 修复不完整     | `core/chinese_calendar.rs:114-132` 仅检查当前年；`year_chips` 实际依赖“当年+次年”，见 P2-3                                                                          |
| #9 toast 步距 120      | ✅ 在位           | `ui.json:269`；`widgets/toast.rs:53`                                                                                                                                |
| #10 drawer_width 测试  | ✅ 随函数改型消解 | `theme.rs:329-332,489-495` 已改固定 350；测试为自反断言（P3-10）                                                                                                    |
| #11 倒计时红字布局     | ✅ 在位           | `pages/countdown.rs:1131-1140`                                                                                                                                      |

**结论：A012 十一条无行为级回退；#3、#4、#8 为“修了但覆盖/扫尾不完整”；A011 #9 的 Info toast 在 0.6.6.5 回退（P3-2）。**

### 一、P0–P3 修复清单

**P0：无。P1：1 条。P2：16 条。P3：19 组。**

#### P1

| #    | 文件:行号                                                                                                                         | 类型  | 描述                                                                                                                                                                                                                                                                                                                       | 建议                                                                                                                                                          | 性质                 | 影响面                                        |
| ---- | --------------------------------------------------------------------------------------------------------------------------------- | ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------- | --------------------------------------------- |
| P1-1 | `accel-app/src/window.rs:108-122,246-253,678-681`；eframe 0.37 `native/glow_integration.rs:708-748`、`epi_integration.rs:384-410` | 1/8/9 | **最小化后 logic 停摆**：eframe 对最小化窗口只跑 `update_logic_only`（不跑 `ui`），而 `logic` 自身不 `request_repaint_after`——`ui` 的重绘请求消失后事件循环 Wait，`bus.drain`/`poll_platform` 停止；`AlarmTriggered` 通知/铃声无人消费，事件通道 64 满后 core 阻塞；`ShowWindow` 未发 `Minimized(false)`，无法从最小化恢复 | `logic` 末尾仅在 `viewport.visible()==Some(false)` 时 `request_repaint_after(200ms)`；`ShowWindow`/探针恢复/Close 升级补 `Minimized(false)`；补心跳纯函数测试 | 新增（架构期未覆盖） | 闹钟服务 / GUI 面板 / 托盘与音频 / 主流程编排 |

#### P2

| #     | 文件:行号                                                                               | 类型   | 描述                                                                                                                                                                                                                                                                                                        | 建议                                                                                                                     | 性质                             | 影响面                             |
| ----- | --------------------------------------------------------------------------------------- | ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | -------------------------------- | ---------------------------------- |
| P2-1  | `core/chinese_calendar.rs:197-233`（配合 `:166-180`）                                   | 1      | **`year_chips` 农历年锚点错位**：农历规则统一用 `lunar_ymd_to_solar(公历年,m,d)`；腊八落在次公历年，除夕只算“下一个公历年春节”前一天。2026-01-04 起算缺 2026-01-26 腊八与 2026-02-16 除夕（后者被假期表“春节”覆盖）；直接查农历却能返回“除夕”                                                               | 轮次改 `[now.year()-1, now.year(), now.year()+1]`；除夕同时算本年/次年候选；补年初/年末 chips 单测                       | 新增（PL014.07 潜伏）            | 农历日历 / GUI 面板                |
| P2-2  | `core/chinese_calendar.rs:202-210,236-242`；`pages/countdown.rs:388`                    | 1/11   | **近期节日返回“假期日”而非“节日”**：`holidays.json` 把 2026-02-15..23 全标“春节”，`upcoming_festivals` 只 `take(5)`；2026-09-28 起算得到五个“国庆节”，UI 只画名称不画日期，远端节日被挤出前五                                                                                                               | 按名称聚合同一假期跨度（取首日/末日），或 UI 增加日期；补跨度/去重单测                                                   | 新增（PL021 0.6.5.2）            | 农历日历 / GUI 面板                |
| P2-3  | `core/chinese_calendar.rs:114-132,202-210`；`config/static/holidays.json:1-97`          | 10/12  | **2027 法定节假日缺失且告警口径不足**：数据上界 2026；当前 2026-11-22 起 `year_chips` 已缺 2027-01-01 元旦（T3 固定表未参与 chips），`holidays_covers_year` 只查当年故不告警；OnceLock 只告警一次，长驻跨年也不再提醒                                                                                       | 装载期同时检查 `current_year` 与 `+1`；`year_chips` 补 T3 固定节日兜底；更新 2027 数据                                   | 遗留（A012 #8 不完整）           | 农历日历 / 运维 / GUI 面板         |
| P2-4  | `core/settings.rs:212-233,168`；`core/interface.rs:478-488`；`app/bus.rs:480-481`       | 1/2    | **旧格式倒计时目标删除后复活**：`migrate_legacy_countdown` 列表为空即重放 legacy `countdown_target`；生产删/加目标从不清该字段。删除迁移来的“我的目标”后 ConfigSaved 重拉再次迁回；重启同样复活。测试 `settings.rs:562-563` 手工清空 legacy 才通过。程序从未发布，按用户定案整体删除旧格式                  | 程序从未发布：旧字段与迁移整体删除，旧键按未知键忽略（FIX013.05 定案）                                                   | 新增                             | 配置体系 / GUI 面板                |
| P2-5  | `core/types.rs:76-90`；`core/weather.rs:780-782`                                        | 2      | **旧天气磁盘缓存整份失效且静默**：0.6.6.5 新增 `DailyPoint.weather_code` 无 `serde(default)`；0.6.6.4 及更早缓存反序列化失败，`disk_cache_read` 的 `.ok()?` 静默 None；30 天内升级用户离线冷启动无缓存上屏。程序从未发布，无历史缓存，仅保留读失败日志                                                      | 程序从未发布：不做旧缓存升级兼容；读失败补 debug 留痕（FIX013.06 定案）                                                  | 新增（0.6.6.5）                  | 天气服务 / 主流程编排              |
| P2-6  | `core/interface.rs:375-395`；`core/world_search.rs:525-527`                             | 1/9    | **国内 geocoding 缓存永不命中**：`parse_geocode` 对 CN/HK/TW/MO 将 `name_en` 设为 `pinyin`，stale 条件却把 `name_en == pinyin` 当旧缓存；刚写入的新缓存也必然 stale，每次搜表外国内城市都走网络                                                                                                             | 删除该判定或改存真正英文名/加缓存版本；补“写后第二次搜索零网络”测试                                                      | 新增（0.6.6.4）                  | 世界时钟 / 天气服务                |
| P2-7  | `core/world_search.rs:161-204,400-474`；`core/interface.rs:54`                          | 2/10   | **世界城市库失败全链静默且损坏库不可恢复**：`load_cities_or_seed` 忽略 `ensure_seed_db` 错误并对 `load_cities` 用 `unwrap_or_default`；`ensure_seed_db` 仅在文件不存在时写 seed；`open()` 的 CREATE/ALTER 失败被吞；`CITIES.set` 无论空否只设一次；DELETE/INSERT 未包事务                                   | 失败记 error；损坏库“临时文件+rename”重建；DELETE/INSERT 包事务；CITIES 仅非空 set；补损坏库/空表重建测试                | 新增（0.6.6.4）                  | 世界时钟 / 天气服务 / 日志         |
| P2-8  | `core/interface.rs:699-716`；`app/bus.rs:466-469`；`app/window.rs:303-319`              | 8/9/11 | **天气失败重试链不随 hero 切换取消**：失败任务捕获旧 `city_task`，600s 后无条件再发 `RefreshWeather{force:false}`；接口不校验当前 hero，app 切 hero 也不取消旧链。离线时每切一次 hero 多一条 10 分钟链，旧城失败仍弹 toast                                                                                  | 重试发送前校验当前 hero，已切走即丢弃；bus 对非当前 hero 只记日志不弹 toast；补 hero 切换测试                            | 新增（0.6.6.5/PL025）            | 天气服务 / GUI 面板 / 日志         |
| P2-9  | `app/window.rs:441-503,713-719`；`app/platform/hotkey.rs:58-75`                         | 1/2/8  | **关闭/退出路径以“句柄存在”代替“能力可用”**：无托盘/热键时点 X 进入 Quit 分支但未发 `CancelClose`，eframe 同帧关闭，SaveNow 回执/Quit/send_close 可能不执行；`HotkeyHandles::new` 在管理器成功但两键都注册失败时返回 `Ok(empty)`，`close_action` 用 `is_some()` 判定为有出口——无托盘时隐藏后无恢复/退出通道 | 进入退出序列先发 `CancelClose`；`HotkeyHandles` 暴露 `has_quit()`；`close_action` 只认托盘（无托盘一律退出）；补退化测试 | 遗留（A005 #7/#28 覆盖不全）     | 配置体系 / 托盘与音频 / 主流程编排 |
| P2-10 | `app/window.rs:459-475,752-768`                                                         | 1/2    | **最大化后重启被重置为 560×420**：退出保存 inner 尺寸；首帧以“屏宽−48/屏高−110”夹取，任一方向超出即整窗回落最小尺寸。最大化 inner 宽=屏幕宽（1920>1872）必触发                                                                                                                                              | 保存时 `maximized==Some(true)` 视同最小化跳过，或存档 maximized 标记并恢复；尺寸判断用真实工作区；补最大化回归           | 新增（PL024）                    | GUI 面板 / 主流程编排              |
| P2-11 | `app/window.rs:337-345,752-768`                                                         | 1/2    | **多显示器坐标基准错误**：`monitor_size` 只有当前显示器尺寸、无原点；`x.clamp(24, monitor.x-w-24)` 把副屏全局坐标夹回主屏，左副屏负坐标夹到 24                                                                                                                                                              | 用 Win32 `MonitorFromPoint`（按存档落点）+`GetMonitorInfoW` 取工作区原点/尺寸，按原点夹取；补负坐标/副屏单测             | 新增（PL024）                    | GUI 面板 / 主流程编排              |
| P2-12 | `app/platform/hotkey.rs:140-152`                                                        | 10     | **热键测试非 hermetic**：测试在 `HotkeyHandles::new()` 返回 Ok 后断言 `handles.ids` 非空；本机已有 accel-app（PID 16824）持有 Ctrl+S/Ctrl+Q 时注册全失败 → `ids` 空 → panic。产品侧注册失败降级正确                                                                                                         | 空注册时 warn 并跳过断言（对照 manager Err 分支）；产品侧两键被占用仍降级不 panic                                        | 新增                             | 测试 / CI                          |
| P2-13 | `pages/clock.rs:306-317,447-453,697`                                                    | 1/2    | **时钟页头日期与宜忌行重叠**：`two_line` 只看视口高≥560，`full_text` 只看页宽≥560；抽屉打开到 780–860 宽（stage≈410–500）且高≥560 时，日期盒右缘约 190，宜忌行宽约 226–298、左缘约 106–178，垂直区间相交，后绘制的宜忌压住日期；stage≈560 时完整文本行 1 也会交叠约 5px                                     | 用实测 `b1_w` 与右栏行宽共同门控；窄舞台退化单行/省略；补 410/560/590 宽测试或 900×720 抽屉打开截图                      | 新增（0.6.5 盒模型重写）         | GUI 面板                           |
| P2-14 | `widgets/ring_glow.rs:179-199,237-240,246-252,289-292,589-593`；`pages/clock.rs:1038`   | 1/2    | **光晕 quad 越过内容区上沿**：`glow_painter` 只设 painter clip，`paint`/`paint_dot`/`paint_ticks` 的 callback `rect` 未与 `content_rect`/表盘盒求交，也未重算 `center_norm`/`size_px`；1440p/4K 大窗下金圈与四正位底光 quad_top 为负，渲染圆心下挤，违反 AGENTS「quad_top ≥ 内容区上沿」                    | 统一 intersect 并重算中心/尺寸；至少 clamp quad_top；补夹取纯函数测试 + 大窗截图（环境可用时）                           | 新增（0.6.6 只修 pad 未修 rect） | GUI 面板                           |
| P2-15 | `pages/world.rs:735-737`；`widgets/field.rs:85-92`；对照 `pages/countdown.rs:1096-1108` | 1      | **世界页搜索框回车失效**：单行 TextEdit 回车先 `surrender_focus`（egui 0.37），同帧 `field_resp.has_focus()` 已 false，`enter = has_focus && Enter` 永不成立；倒计时页已用 `lost_focus` 并注释同一原因                                                                                                      | 改 `lost_focus() && Enter`（与倒计时页同款）；真窗回车走查                                                               | 新增                             | GUI 面板                           |
| P2-16 | `pages/alarm.rs:446-461`；`core/interface.rs:724-738`；`base.json:28`                   | 13/2   | **闹钟添加失败静默并清空草稿**：非法 HH:MM 只 `warn!`，无红字/Toast；达 `max_alarms=10` 时后端拒绝只回 `AlarmsChanged`，UI 在发送前已清空标签/时间，用户看到输入消失却无提示（对照页退化）                                                                                                                  | 恢复内联「输入错误！」或统一 Toast；草稿仅在确认新增后清空；上限时禁用/提示                                              | 遗留（0.6.5 重写后仍无）         | GUI 面板 / 闹钟服务                |

#### P3

| #     | 文件:行号                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | 类型    | 描述                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | 建议                                                                                                                                                                         | 性质                    | 影响面                            |
| ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------- | --------------------------------- |
| P3-1  | `base.json:5`；`ui.json:4,5,8,15,25,42-48,215,226,227,277,283,386,397`；`font_profile.rs:96-98`；`world_search.rs:493`；`Cargo.toml`；`base.json:2`                                                                                                                                                                                                                                                                                                                                                                                                                           | 3/12    | **配置死键/双源/版本族**：`rate_step` 零读取；`scale.hero`/`font_profile.sizes.hero`、`layout.card_pad`/`slider_track`/`field_pad_y`/`select_pad_y`、`spacing.xxl`、`colors.lume_dim`/`on_accent`（仅死控件或对比度测试）、`motion.hover_ms`/`press_ms`（仅死控件）、`card_press_ms`、`alarm_pulse_ms`（`alarm_pulse_since` 只写不读）、`font_profile.*.cjk_ink_grids` 零消费；`font_profile.sizes` 与 `scale`/`layout.readout_*` 双套字号且无一致性锚定（28 档重复两份）；geocoding `count=8` 与 `search_popup_max_results` 同值双源；双 crate 版本仍 0.6.5（产品 0.6.6.5），app 说明区写 0.6.3，core 说明区「chrono-tz 仅 dev」与 `valid_timezone` 生产使用相反                            | 逐键接线/删除；字体尺寸由 profile 反推或校验；Cargo 版本与说明区统一；`count` 入 base token；新增 token 消费测试                                                             | 新增/遗留混合           | 配置体系 / 文档                   |
| P3-2  | `widgets/select.rs`、`chip.rs`、`icon_button.rs`、`spinner.rs`；`slider.rs:39-126`；`box_stack.rs:49`；`bus.rs:259-277`；`tools/alarm_text.rs:26`；`types.rs:48-62`；`weather_codes.rs:57-60`；`chinese_calendar.rs:301-323`；`interface.rs:351,193`；`weather.rs:264`                                                                                                                                                                                                                                                                                                        | 5       | **零生产调用/死代码族**：select（269 行）、chip（126）、icon_button（106）、spinner（30）四模块零生产调用；`slider::show/draw/fill_geometry/knob_center_y` 已被 rate_strip 取代；`BoxStack::inset` 零调用；`Toast::info` 在 b7eb4aa 移除“已切换至”生产者后零调用（A011 #9 回退）；`format_sound_button_name` 与铃声 UI 一同悬空；`TimeInfo::standard_time/custom_hour`、`weather_codes::unknown`、`get_lunar_extras/get_lunar_info/get_lunar_bundle`、`PresetSound::value/display_names/index`、`AlarmManager::max_alarms/get_alarm`、`get_world_city_entries`、`format_weather_info` 仅测试或零调用；`TimeInfo/UiPreferences/UserConfig/CountdownTarget/WorldCityEntry` serde derive 零消费 | 删除；保留为协议面的登记理由并补可失败锚定（ThemePref 先例）；select 若保留必须补鼠标开合                                                                                    | 新增/遗留               | 跨模块 / 文档 / 测试              |
| P3-3  | `AGENTS.md:28`；`w.study.md:4,47,56,136,159`；`u.UI_GLOSSARY.md:152,387`；`u.UI_MAP.html:4037`；`m.milestone.md:6,551-559`；`y.problems.md:11-24,83`；`README.md:105-122`                                                                                                                                                                                                                                                                                                                                                                                                     | 6       | **项目文档与现树漂移族**：AGENTS 仍列 `data::cities`（已删）；w.study 仍写“侧栏导航”“cities 数据表”“抽屉 280..400”“geocoding 下次命中缓存”；UI 术语表/标注图仍写抽屉 `clamp(32%,320,400)`（代码固定 350）；m.milestone 仍写 wgpu、“后续版本”继续列已完成 PL019 与已实现的自定义城市；y.problems 状态表缺 #13–#18、标题仍 #9–#15；README 结构漏 `continents.json`                                                                                                                                                                                                                                                                                                                             | 按 0.6.6.5 现树逐条订正；UI 术语表补 K2/K12 已无生产调用的事实                                                                                                               | 遗留+新增               | 文档                              |
| P3-4  | `main.rs:70,77`；`window.rs:194,920,1565-1580`；`theme.rs:186,280`；`bus.rs:13,53,63,56`；`pages/clock.rs:3,50`；`pages/countdown.rs:2`；`pages/world.rs:197,1086`；`pages/alarm.rs:2,467,471`；`pages/mod.rs:266-268`；`pages/weather.rs:559,644,740`；`clock.rs:50`；`types.rs:18,21,183`；`lib.rs:3,29`；`interface.rs:192,1001,396,1008`；`weather.rs:775-776,949`；`Cargo.toml:35`；`alarm.rs:637`；`static_config.rs:78-91`；`world_cities.rs:6`；`day_cache.rs:6-7`；`slider.rs:174`；`page_header.rs:1,102`；`primary_button.rs:1,70`；`field.rs:106`；`toast.rs:189` | 6       | **源码注释/说明区失实 + import 规范族**：侧栏导航/设置浮窗/CentralPanel/外框矩形残留；“200ms 边距”应为 20px；world“内置 50 城”现 291；`day_progress` 注释“24:00=1”与代码/测试 0 相反；TimeInfo“标准秒缓存”已换日缓存；lib“前端仅经 interface”与 A005 #12 只读直取矛盾；缓存上限仍写“30 天”、重试“10 分钟”、日志“半小时”；chrono-tz“仅 dev”相反；`world_cities::pinyin_of` 函数体内 `use` 违反顶层 import；day_cache import 顺序错；motion 注释 3.5Hz/ζ0.55 与 token 4.2/1.0 相反；title 版本口径与 AGENTS 相反；crash 注释承诺“回溯”但实现无 Backtrace；`weather_week_icon_size` 实际只作行高下限；clock/countdown/world/alarm/pages/mod 多处盒高/尺寸/结构说明与现树不符                    | 按现行 token/结构逐处订正；函数内 import 上提；探针 env 文档补 HIDE/SHOW 与“存在即开”口径                                                                                    | 新增/遗留               | 文档 / 代码规范                   |
| P3-5  | `alarm.rs:197-206,249-280,551-593,1013-1025`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | 2/10    | **闹钟装载/状态防御**：非法非空 `created_at` 原样装载 → `scheduled_at=None` → 启用的一次性闹钟永不触发且无 warn；空/重复 `id` 不去重，`toggle/remove/get` 只命中第一条；过期一次性条目仍可手动重开成永久哑闹钟；A012 #3 的 9999 测试因夹具是重复闹钟而未覆盖过期分支                                                                                                                                                                                                                                                                                                                                                                                                                         | 装载期校验 created_at 并禁用/拒绝；id 唯一化；`toggle_alarm` 加过期判定；测试夹具改一次性                                                                                    | 新增/遗留               | 闹钟服务 / 配置容错 / 测试        |
| P3-6  | `day_cache.rs:28-32,46-66`；`time_dilation.rs:40,46,76-80,111-165`；`interface.rs:163-168`；`slider.rs:89`                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | 3/9/10  | **日缓存/时辰冻结 + SetRate 丢缓存**：`config/lunar_day_cache.json` 未 token 化、无路径注入、tmp 不带 pid、`to_string_pretty` 失败静默、模块零单测；`DateKey` 只含年月日，`lunar_info` 的时辰冻结在当天首次调用；拖倍率每帧 `TimeDilation::new` 整体替换对象，`day_cache=None`，只读安装目录下每 tick 重算黄历                                                                                                                                                                                                                                                                                                                                                                               | 路径 token/注入；tmp 带 pid；失败 warn；时辰从日缓存剥离；`set_rate` 原地改倍率或把日缓存移出对象；补 roundtrip/跨日/跨小时/只读目录测试                                     | 新增（PL020）           | 配置体系 / 时间膨胀 / 测试        |
| P3-7  | `weather.rs:654-681`；`settings.rs:103-120`；`pages/mod.rs:61-67`；`interface.rs:871-874`；`weather.rs:819-826,889-896,908-910`                                                                                                                                                                                                                                                                                                                                                                                                                                               | 7/10/13 | **天气代理链路**：非法代理地址直接打印 `policy.server`，可能泄漏 `user:pass@host`；`normalize_proxy` 仅凭 `contains('=')` 拆 Windows 串，含 `=` 的密码被静默禁用；`refresh_proxy` 在“当前无代理/目标非法”时提前 return，invalid 警告永不输出；设置页代理地址只在 `lost_focus/Enter` 保存，ESC/点 X 关闭抽屉会丢失输入；`set_weather_proxy` 先应用策略再保存；`fetch_json_url` 仅 Network 错误走代理，`fetch_by_coords` 对 Parse 也走代理，双通道策略漂移                                                                                                                                                                                                                                     | 日志走 `proxy_label`；仅无 `://` 时拆分协议串；invalid 提前告警；地址关闭抽屉时保存或 debounce；保存成功后再应用/失败回滚；抽统一 fetch 通道                                 | 新增（0.6.6.1/2）       | 天气服务 / 配置体系 / 日志 / 安全 |
| P3-8  | `file_io.rs:16-18,105-124`；`weather.rs:758/779`；`world_search.rs:500-560`；`interface.rs:331-336`                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 7/2     | **IO/路径/基础校验加固**：`ACCELWORLD_WRITE_ROOT=""` 使空白名单根，`starts_with("")` 恒真 → 任意路径可写；`write_text_atomic` 公开且不做白名单，rename 重试在 tokio worker 内 `thread::sleep` 10/20/30ms；天气磁盘缓存文件名直接用城市名，含 `/ \` 时可越目录（当前 API/表名不可达，属纵深防御）；`parse_geocode` 不校验 lat/lon 范围、`add_world_city_entry` 只校验 tz                                                                                                                                                                                                                                                                                                                      | 过滤空写根并要求绝对路径；`write_text_atomic` 私有/自校验，异步 sleep；城市文件名哈希/白名单；geocode 侧复用 `LAT_RANGE/LON_RANGE` 与 `valid_timezone`                       | 新增                    | 配置体系 / 安全 / 天气服务        |
| P3-9  | `interface.rs:769-786,819-827,880-890,331-348`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | 8/11    | **事件/生命周期语义残余**：`SearchWorldCity` 任务未纳入 Quit abort 集合，最坏约 45s 才释放 evt_tx；`RemoveWorldCity(hero)` 前置通过但方法拒绝时仍发 `ConfigSaved(false)`（UI 当前不暴露）；`AddWorldCityEntry` 的 SQLite 失败也发 `ConfigSaved(false)`；`Toast::info` 已无生产者                                                                                                                                                                                                                                                                                                                                                                                                             | 搜索任务入 JoinSet/取消令牌；hero 拒绝前置化；`ConfigSaved(false)` 只留真 IO 失败；恢复或删除 Info toast                                                                     | 新增                    | 主流程编排 / 世界时钟 / GUI 面板  |
| P3-10 | `text_probe.rs:83-99,163,176`；`layout_probe.rs:12-15`；`window.rs:1023-1043`；`interface.rs:54`；`world_search.rs:648-672`；`alarm.rs:551-593`；`theme.rs:489-495`；`countdown.rs:1156-1208`；`world.rs:1099-1140`；`rate_strip.rs:305-312`；`settings.rs`（无测试）                                                                                                                                                                                                                                                                                                         | 10/2    | **探针/测试卫生**：`text_probe::line` 忽略 `InkKind`，数字/拉丁盒高探针错值；`layout_probe.rs` 缺文件尾说明区，`env::var(...).is_ok()` 使 `=0` 也开启；`ACCELWORLD_UI_SHOT` 未自动豁免几何存档；`AppInterface` 固定 `WorldSearch::new()`，测试读写 exe 目录 `world_cache.sqlite`；world_search 测试临时目录部分不清理；`audio` 测试真实播放；`alarm::from_value_list` 内部取 `Local::now` 不可注入；A012 #1 空草稿门、世界搜索 Enter、rate_strip 键盘落盘、时钟页头碰撞、设置代理 Esc、Toast Info 均缺测试；`box_stack/page_header/switch/primary_button/list_scroll` 无测试                                                                                                                 | 使用传入 kind；补说明区并统一 env `== "1"`；UI_SHOT 自动 `test_no_save`；WorldSearch 注入构造/沙箱；测试 RAII 清理；播放测试可选/静音；补行为级测试                          | 新增                    | 测试 / 文档                       |
| P3-11 | `window.rs:1569-1571,246-253`；`world_search.rs:400-474`；`time_dilation.rs:100-104,118-125`；`main.rs:51-53`                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | 9/6     | **性能/隐藏绘制**：`Visible(false)` 隐藏到托盘时 `ViewportInfo.visible()` 仍为 true（只看 minimized/occluded），窗口继续按 tick 约 10fps 全量绘制，与“隐藏期不重绘”注释相反；`world_search::open()` 每次连接都执行 4 条 CREATE + 6 条 ALTER；高倍率 tick 最坏 2ms（500 次/秒）且每 tick 克隆宜忌数组；FPS 探针用 `clock_tick_ms` 计算预期，rate 365 时与实际 tick 偏离                                                                                                                                                                                                                                                                                                                       | 隐藏时降频/真停绘；DDL 改 `PRAGMA user_version` 迁移一次；高倍率下共享/借用缓存或钳 tick；探针读 `tick_interval_ms`                                                          | 新增/遗留               | GUI 面板 / 性能 / 测试            |
| P3-12 | `window.rs:1217-1221`；`tools/clock.rs:10-30`；`font_profile.rs:33-43`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | 2       | **防御性 panic**：非 MiSans 且系统字体未命中时未插入 `"cjk"`，`install_weight_families` 仍把 `cjk` 放入 medium/semibold 列表；epaint 对缺名字体 panic（token 改字体/无 msyh 环境可达）；`split_lunar_info` 同时含两标记但逆序时 `expect` panic；`font_profile` sizes 为空时 `sizes[0]` panic                                                                                                                                                                                                                                                                                                                                                                                                 | 仅 cjk 已插入时 push；逆序用 `if let` 处理；build 校验非空/快速失败带中文文案                                                                                                | 新增/遗留               | GUI 面板 / 测试                   |
| P3-13 | `pages/alarm.rs:447-454`；`README.md:37`；`tools/alarm_text.rs:26`；`window.rs:1054`；`notify.rs:20`；`main.rs:15`；`logging.rs:142-158,187`；`ui.json:6-7`；`tools/motion.rs:45`；`bus.rs:56`；`theme.rs:280`；`weather.rs:303`                                                                                                                                                                                                                                                                                                                                              | 6/11    | **功能/文档口径不一致**：README 宣称“预设/自定义铃声”，但闹钟页只写默认 `default_sound_type/value`，无铃声选择入口（Python 有 sound_combo；`format_sound_button_name` 悬空）；窗口标题去版本与 AGENTS“标题一律读 version”冲突；保存失败通知写死 `.logs/`，与 `logs_dir` token 双源；crash 注释承诺回溯但只有位置/消息；motion 注释 3.5Hz/ζ0.55 与 token 4.2/1.0 不符；`FetchErr::StaleServed` Display 输出“5 秒前 前缓存”双“前”                                                                                                                                                                                                                                                              | README 与 UI 能力对齐（恢复铃声入口或删特性描述）；AGENTS 标题口径改为“显示版本的表面读 Static”；通知用 token；补 Backtrace 或订正注释；motion 注释跟 token；修 Display 文案 | 新增/遗留               | 文档 / GUI 面板 / 日志            |
| P3-14 | `pages/countdown.rs:275,526-528,794-814,863-885,1149-1152`；`tools/countdown.rs:93-98`；`interface.rs:458`                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | 1/2     | **倒计时窄窗/长名/天数/空白名**：560×420 时列表视口≈35 < row_h≈50，目标卡全部不绘制，空态 CTA 仍显示；目标名只量宽不 fit/clip，长名压剩余时间；`format_remaining` 的 `{days:02}` 无上限、目标年份允许 9999，4 位天数已溢出固定“000”槽；名称只判 `is_empty()`，`"   "` 可通过并落盘                                                                                                                                                                                                                                                                                                                                                                                                           | 允许部分卡滚动/压缩固定头或提示“窗口过矮”；统一省略号+hover 全文；动态天数槽/限制年份；双侧 trim 后校验                                                                      | 遗留+新增               | GUI 面板                          |
| P3-15 | `pages/world.rs:682-689,954-996,418-422,653-659,278-292`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 1/2/11  | **世界页长文本/行焦点**：搜索弹层 `popup_text_row` 不换行/不截断，长错误（约 20 CJK）与长 admin1 超出 350 抽屉；结果第二行只缩 gap，放不下仍溢出；城市行 `Sense::click()` 并画焦点环，但无 `clicked()`/Enter 动作；hero 城市名只量宽不 fit/clip，长名可压大号时间                                                                                                                                                                                                                                                                                                                                                                                                                            | 弹层统一 `fit_text`/换行，错误行允许两行；行改 `Sense::hover()` 或补整行点击/Enter；hero 省略号+hover 全文                                                                   | 新增                    | GUI 面板                          |
| P3-16 | `widgets/ring_glow.rs:28,338-347,402-412`；`pages/clock.rs:878-884,1086-1093`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | 1/11    | **GPU 颜色 alpha 参数失效**：FS 的 `u_alpha` 独立，`paint_pill`/`paint_dot` 恒传 1，只取 RGB；`with_alpha(color,255*t)` 的胶囊淡入无效，数字底光 `with_alpha(lume,110)` 实际不透明                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 将 `color.a()/255` 写入 `u_alpha`，或删除无效参数；补截图                                                                                                                    | 遗留                    | GUI 面板                          |
| P3-17 | `widgets/rate_strip.rs:135-158,302`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 6/13    | **倍率条键盘步进不落盘**：方向键只发 `on_change`（SetRate），`on_commit`（ApplyRate）仅由拖动/点击触发；说明区却写“键步长即时落盘”；正常退出 SaveNow 兜底，异常退出/崩溃会丢                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | 移植 `slider` 的 400ms 去抖 commit 或按键释放提交；补键盘提交测试                                                                                                            | 新增                    | GUI 面板 / 配置体系               |
| P3-18 | `widgets/box_stack.rs:4`；`ui.json:219`；`pages/alarm.rs:48,51,416`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | 3/12    | **间距 token 双源**：抽屉四页硬编码 `BOX_GAP=10`，时钟/天气用 `layout.page_box_gap=20`；`page_box_gap` 无法控制抽屉页。闹钟 footer 位置写死 `body_rect.bottom()+10.0`，高度却用 `footer_gap` token，改动即间隙不等/重叠                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 新增 `drawer_box_gap` token 或统一读 `page_box_gap`；闹钟改 `footer_gap`                                                                                                     | 遗留                    | GUI 面板 / 配置体系               |
| P3-19 | `widgets/toast.rs:144-166`；`pages/countdown.rs:366-412,424-441,709-728`；`pages/world.rs:840-998`                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | 11/6    | **焦点可见性缺口**：自绘可点控件可 Tab 聚焦、Enter/Space 会合成 click，但无 `has_focus` 视觉：toast 关闭、节日项、空态 CTA、中国结、搜索候选行均无焦点环；PL017.17 声称已全量补                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | 统一 1.5px `ink.knob` 焦点环；补键盘走查                                                                                                                                     | 遗留（PL017.17 未全量） | GUI 面板                          |

### 二、参考级观察项（已归拢，2026-12-04）

> A013 的 29 条已按“已处理 / 条件豁免 / 永久豁免”归拢：修复项见 `x.progress.md` FIX013 与 FIX014.24–.34，豁免项见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

- **A012 十一条无行为级回退**；core 124 项测试全绿，app lib 96/97（唯一失败为热键测试的环境占用，非产品逻辑）。
- **天气解析/传输层纪律扎实**：null/错型/缺失分档、hourly/daily 独立判定、长度一致性、weather_code 标量语义、httpmock 五路径与双通道测试覆盖清晰；世界城市 SQL 全部参数化，291 城 seed 实测一致。
- **总线与生命周期设计**：CmdQueue 满通道待发、副作用线程隔离、退出 SaveNow 回执/超时、Close 1s/2s/3s 自愈、托盘/热键纯函数映射，均为可测结构。
- **文字盒/字体表**：`text_metrics`/`text_ink` 默认路径不读 bbox，盒底对齐与三线关系有测试锚定；对比度门禁落地为可失败断言。
- **平台降级**：托盘/热键/通知/音频失败一律降级日志不崩；非 Windows 桩同形。
- **审计机制有效性**：本轮通过 eframe/egui 框架源码抓到 A00x 历轮未覆盖的 P1（最小化 logic 停摆），并复核出 A012 #3/#4/#8 三处“修了但未闭环”。

---

## 附录 PL030：天气更新可靠性——双通道并发、快速重试阶梯与失败文案（2026-11-30 立项/实施）

#### 背景与证据

- 2026-11-30 22:33 启动实测：直连 5s 连接超时；随后按 `weather_retries=3` 连续三次走系统代理（`http://127.0.0.1:10808`），三次均在 Connect 阶段超时；最终回退 7 天前磁盘缓存，提示“更新失败…点刷新重试”，600s 后才再试。
- 同期 22:36 用 curl 走同一代理访问 Open-Meteo 返回 200（0.67s）；22:40 重启程序直连 1s 内更新成功；22:41 探针直连 200（3.7s）、代理 200（0.63s）。
- 结论：失败不是代理开关未生效，而是启动瞬间直连与代理上游同时不可用（线路/节点抖动）；现有链路把“一次启动失败”放大成“10 分钟内一直显示失败”。

#### 目标

1. 双通道并发：直连与代理同时发出，先成功者胜出；任一通道健康即可在 1s 级完成首拉。
2. 快速重试：网络失败后 5s / 15s / 30s / 1m / 2m 共五次；仍失败回落 600s 长周期。
3. 重试链身份：主动刷新（启动/hero 变更/30 分钟）开启新链，旧链自动失效，切城来回不叠加。
4. 失败文案与能力一致：不再提示“点刷新重试”（天气页无手动刷新），改为自动重试口径。

#### 方案

##### 1｜双通道并发竞速（weather.rs）

- `fetch_json_with_fallback`：
  - 无代理通道：保持现状（直连 + `weather_retries` 内层重试）。
  - 有代理通道：直连与代理两个 `fetch_json_once` future 同时 pin，`tokio::select!` 取先完成者；胜者 Ok 立即返回，另一 future 直接 drop（取消在途请求）。
  - 先完成者失败则继续 await 另一侧；两侧都失败按现口径合并：任一侧 `Network` → `FetchErr::Network("直连与系统代理均失败")`，否则返回直连错误。
  - 竞速轮每通道只发一次，内层 `retry` 不叠加（重试交给外层阶梯）；`weather_retries` 仅单通道模式使用。
  - 日志：落败侧失败在最终成功时降为 debug（避免每次启动一条假失败 WARN）；双失败保留两侧 warn 与完整 `source` 链；胜出通道可 debug 记录。
  - 天气与 geocoding 共用该入口；每次拉取仍先 `refresh_proxy()` 重读策略。
- 设计理由：正常网络下快侧通常 <1s，慢侧被 drop；30 分钟级刷新与低频搜索的额外一次请求可忽略，换来的是不再固定先等直连 5s。

##### 2｜快速重试阶梯（interface.rs + base.json）

```text
第 1 次  5s
第 2 次 15s
第 3 次 30s
第 4 次  1m
第 5 次  2m
之后     weather_fail_retry_delay_s（600s）长周期
```

- 新 token `weather_retry_ladder_s: [5, 15, 30, 60, 120]`；新增 `Static::base_i64_list` 读取（缺键/错型 panic 带键名，与 `base_str_list` 同纪律）。
- 仅网络类失败（`FetchErr::Network` 或 `StaleServed{source: Network}`）进入阶梯；解析类错误不重试（沿用现语义）。
- 成功即清零；主动刷新（启动首拉 `force=true`、30 分钟自动刷新 `force=true`、hero 变更 `force=false` 但城市变化）重置阶梯并开启新链；同城 `force=false` 重试延续当前阶梯。
- 重试沿用 `force=false`：内存缓存/磁盘缓存可命中时零网络；每次发送前复核 hero（FIX013.09 保留）。

##### 3｜重试链身份（epoch）

- `AppInterface` 增加单城重试状态 `{ city, stage, epoch }`（hero 即天气城市，单链足够）：
  - `force=true` 或请求城市与当前链不同（hero 变更）时：`epoch += 1`、`stage = 0`、记录 city；
  - 同城 `force=false` 重试沿用当前 epoch/stage（不重置）；
  - 失败任务只在 `epoch` 匹配时排下一次；hero 切走再切回、或触发新一轮主动刷新后，旧链自动作废；
  - 成功且 epoch 匹配时清零 stage。
- 防止 5 次阶梯把“旧链 + 新链”叠加成双倍请求。
- 实现：阶梯选择抽纯函数 `retry_delay(stage, ladder, long_delay)`，链状态抽纯结构 `WeatherRetryChain`（`begin(city, force)` / `advance` / `is_current`）；单测不实睡 230s，tokio 任务只负责 sleep + 发命令。

##### 4｜文案（失败行 + 设置代理说明）

| 场景             | 现文案                                   | 新文案                                                         |
| ---------------- | ---------------------------------------- | -------------------------------------------------------------- |
| 有缓存但拉取失败 | `…；正在显示7 天前的缓存，点刷新重试`    | `稍后自动重试；显示7 天前缓存；{source}`                       |
| 无缓存、网络失败 | `网络请求失败: …`                        | `稍后自动重试；网络请求失败: …`                                |
| 解析类失败       | 原样                                     | 原样（不承诺自动重试）                                         |
| 设置代理开关     | `关闭后天气只直连；打开后直连失败走代理` | `关闭后仅直连；打开后直连与代理并发`（单行，需容下开关左侧宽） |

- 天气页自 PL029 起无手动刷新按钮，文案不得再指向不存在的交互；设置页描述同步并发语义（`pages/settings.rs`）。
- “稍后自动重试”前置：错误行单行 `text_fit` 截断时仍先显示动作；截断时 hover 显示完整 reason。

##### 5｜参数与文件

| 项                           | 值/位置                                                                                                                  |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `weather_retry_ladder_s`     | `[5, 15, 30, 60, 120]`（base.json 新增）                                                                                 |
| `weather_fail_retry_delay_s` | 600（保留，阶梯耗尽后的长周期）                                                                                          |
| `weather_retries`            | 3（保留，仅单通道模式）                                                                                                  |
| `weather_connect_timeout_s`  | 5（保留）                                                                                                                |
| 代码                         | `accel-core/src/weather.rs`、`accel-core/src/interface.rs`、`accel-core/src/static_config.rs`、`config/static/base.json` |
| UI                           | `accel-app/src/pages/weather.rs`（错误行随 reason）/ `pages/settings.rs`（代理说明文案）                                 |

##### 6｜同步清单（实施时必须逐项过）

| 类别      | 位置                                                                                                                                                                          | 同步内容                                                                        |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| 规则      | `AGENTS.md` 天气网络策略段                                                                                                                                                    | 直连优先改并发竞速；600s 改阶梯 + 长周期；token 清单补 `weather_retry_ladder_s` |
| 用户文档  | `README.md` 特性天气行、使用说明天气行、常见问题 Q3、项目结构节核对                                                                                                           | 并发通道、5 次阶梯 + 600s、失败文案不含手动刷新；README 版本徽章                |
| 分析文档  | `w.study.md` 总览（22）、文件树（42）、3.5 节（109/112/121/124）                                                                                                              | 双通道改并发；`weather_retries` 仅单通道；重试阶梯与 epoch                      |
| UI 文档   | `u.UI_GLOSSARY.md` G9、I13 与基线 3/277/483；`u.UI_MAP.html` 设置 I13、G9/J1 toast 示例、标题/badge/页脚                                                                      | 错误行改“稍后自动重试”；代理说明改并发；版本基线 0.6.6.8                        |
| 问题记录  | `y.problems.md` #18 状态行                                                                                                                                                    | 追加“PL030 起并发 + 阶梯”注记；原根治描述保留为历史                             |
| 里程碑    | `m.milestone.md` 顶部                                                                                                                                                         | 新增 0.6.6.8 节；旧“待发布 V0.6.6.7”改已发布；不改写历史条目                    |
| 计划/进度 | `z.plan.md` 顶部状态行；`x.progress.md` 头部版本/状态/总数                                                                                                                    | PL030 实施完成后同步；总数 726 → 734（8 项）                                    |
| 源码注释  | `weather.rs` 构造 / `fetch_by_coords` / `fetch_json_with_fallback` / 说明区；`interface.rs` 重试注释与说明区；`static_config.rs` 访问器清单；`pages/settings.rs` 代理说明文案 | 删除“直连优先 / 10 分钟 / 600s 唯一”旧口径；写清竞速、阶梯、epoch               |
| 版本      | `base.json` 0.6.6.8；README 徽章；UI 文档基线；Cargo 前三段                                                                                                                   | 单一来源，Cargo 前三段保持 0.6.6                                                |
| 历史      | `z.plan.md` 附录 PL025/PL027/PL029；`x.progress.md` 已完成项；`m.milestone.md` 旧版本节                                                                                       | **不改写**；PL030 为现行口径                                                    |

#### 验收

- httpmock 三例：直连慢/代理快 → 取代理且总耗时≈快侧；代理慢/直连快 → 取直连；双失败 → 合并 Network。
- 重试阶梯单测：`retry_delay` 五档顺序与 600s 回落、`WeatherRetryChain` 的 force/城市变化重置与 epoch 过期不发送（纯结构，不实睡）。
- 文案单测/快照：StaleServed 与网络失败 reason 以“稍后自动重试；”开头，不含“点刷新”；截断 hover 全文。
- 文档/版本：`rg` 无“点刷新重试 / 直连失败走代理 / 10 分钟后端自动重试”等旧口径（历史记录除外）；`rg "0.6.6.7"` 仅历史条目命中；README 徽章/UI 基线/`base.json` 一致为 0.6.6.8。
- 真机：启动瞬间断网再恢复，日志应出现 5s→15s→30s→1m→2m 阶梯并在恢复后自动更新；全程天气页可显示旧缓存。
- `pwsh rs/ci.ps1` ALL_GREEN。

#### 状态

- 2026-11-30：已实施（PL030.01–08）；app 105 + bin 1 + core 143 = 249 通过；clippy `-D warnings` / fmt 通过；版本 0.6.6.8。
- 真机：23:33 双通道失败后 5s/15s/30s/60s 阶梯重试，60s 档网络恢复并自动更新成功；随后冷启动首拉 <1s 完成（2026-11-30）。

## 附录 PL031：天气页高度跌落（2026-12-01 立项/实施）

#### 目标

1. 可用高度不足时，先减七日天数：7 → 6 → 5 → 4 → 3；标题、周范围、行数同步。
2. 3 日仍不足时，只压缩三处间隔：页头横线→hero、hero→体感三项、体感三项→温度折线；三者共用一个 `gap`，按 `weather_degrade_gap_step` 从 `page_box_gap` 降到下限。
3. `gap` 到下限仍不足时，移除三日周块；方案到此结束。
4. hero 不压缩，体感三项保留；方案到周块消失结束，不定义后续行为。

#### 当前高度链（示例值；代码与测试必须现算）

| 块 / 间隔       |                                        当前值 |
| --------------- | --------------------------------------------: |
| 页头→hero（G0） |                       20（内容顶 10 + 补 10） |
| hero            |                68 = 10 + 27.5 + 5 + 15.5 + 10 |
| hero→体感（G1） |                                            20 |
| 体感三项        |                          29 = 11.5 + 5 + 12.5 |
| 体感→折线（G2） |                                            20 |
| 折线最低        |     141.5 = `weather_plot_min_h` 132 + 轴 9.5 |
| 折线→周块（G3） |                                            20 |
| 周块 N 天       | 13.5 + 20N（标题 11.5 + 10 + N×12 + (N−1)×8） |
| 错误行（若有）  |      `error_h + page_box_gap`（固定，不跌落） |

合计：

```text
7 日 472
6 日 452
5 日 432
4 日 412
3 日 392
3 日 gap19..10：389 → 362（每降 1px gap，合计少 3px）
周块消失 gap10：268.5
```

> 以上仅为当前 token 的说明值，不进入代码与测试断言；实现必须按块高与 gap 槽位现算。

#### 跌落顺序（唯一顺序，无第四步）

```text
A. gap = page_box_gap，天数 7→3，周块显示
B. 天数 = 3，gap 按步进从 `page_box_gap` 降到 `weather_degrade_gap_min`，周块显示
C. gap 到下限仍不够，周块整体消失
结束
```

- 每次跌落变化都会让折线吃掉释放的高度；折线不足最低值时保持折线最低值。
- C 之后方案结束，不再定义任何新行为。
- G3（折线→周块）固定 `page_box_gap`，不属于三处可压间隔；周块消失时一起消失。

#### 求解器

新增纯函数 `plan_weather_layout`：

```text
输入：可用高、是否有错误行、实测高度与 token
输出：显示天数（0 或 3..7）、gap、是否显示周块、折线高
```

规则：

- 数据固定 7 天且逐小时必定存在：上限 = `weather_forecast_days`（7），下限 = `weather_week_min_days`（3）。
- 判断“放得下”一律用折线最低值；放得下后折线高 = 可用高 − 其余块高度。
- 预算按块列表求和：顶层间隔 + Σ(块高 + gap_after)；不使用固定基数或固定倍数。
- 阶段 A 从上限递减到下限，取第一个放得下的天数。
- 阶段 B 固定下限天数，`gap` 按 `weather_degrade_gap_step` 从 `page_box_gap` 递减到 `weather_degrade_gap_min`。
- 阶段 C 关闭周块；方案到此结束，不定义后续行为。
- 顶部间隔 = `max(gap, drawer_content_pad_top)`；`gap` 到下限时页面顶 = `drawer_content_pad_top`。
- 错误行只增加 `error_h + page_box_gap` 固定高度，不进入 gap 阶梯，也不改变三处 gap 的定义。

#### 绘制与结构

- `draw_week` 增加 `days` 参数，按天数截取 `daily`，周范围按显示天数重算。
- 标题映射：7 七日、6 六日、5 五日、4 四日、3 三日。
- hero 绘制与 `hero_height` 不改；体感三项不改。
- `BoxStack` 现有单一 gap 无法表达 G3 固定 `page_box_gap`；增加按块指定下一段间隔的入口（`next_with_gap` 或等价），仅天气页使用。
- 顶部 `top_extra = max(gap − drawer_content_pad_top, 0)`。
- 错误行之后固定 `page_box_gap`；折线之后固定 `page_box_gap`；周块消失时跳过周块及其间隔。

#### 参数

| 项                     | 值/来源                              |
| ---------------------- | ------------------------------------ |
| 天数上限               | `weather_forecast_days`（现有）      |
| 天数下限               | `weather_week_min_days`（新增 3）    |
| gap 上限               | `page_box_gap`（现有 20）            |
| gap 下限               | `weather_degrade_gap_min`（新增 10） |
| gap 步进               | `weather_degrade_gap_step`（新增 1） |
| 页面顶边距             | `drawer_content_pad_top`（现有 10）  |
| hero/metrics/周块/折线 | 现有 token + `font_profile` 盒高     |

- 所有块高与间隔均为当前 token / 字体表的派生结果，代码不得写死；预算按块高与 gap 槽位求和，不使用固定基数或固定倍数。
- 标题中文数字映射属 UI 文案，保留代码映射；布局数值不写死。

#### 验收

- 求解器矩阵：用运行时块高现算边界，不写死结果值；覆盖 7→3、gap 20→10 每一档、周块关闭。
- 错误行固定增加 `error_h + page_box_gap`，不参与 gap 阶梯，也不改变三段顺序。
- 不测试低于 3 天或 forecast 天数变更。
- 标题 7–3 映射；周范围按显示天数变化。
- 真窗截图：720/650/600/560/520/480/440/420 高度 + 560×420，确认无重叠、无裁切、标题与行数一致。
- `pwsh rs/ci.ps1` ALL_GREEN；实施版本 0.6.6.9。

#### 非目标

- hero 上下 padding、行距、第二行不压缩。
- 体感三项不删除。
- 不把“整页滚动”作为方案步骤；方案到周块消失结束。
- 错误行不参与跌落，只增加固定高度。
- G3 不参与 20→10；周块消失时一起移除。

#### 状态

- 2026-12-01：已实施（PL031.01–07）；app 111 + bin 1 + core 143 = 255 通过；clippy `-D warnings` / fmt 通过；版本 0.6.6.9。
- 真窗矩阵：960×720/650 七日、960×600 五日、960×560/520 三日、960×480/440/420 周块隐藏、560×420 窄窗周块隐藏；hero/体感/折线保留，无重叠与裁切。

## 附录 PL032：设置页减法、块盒子化与抽屉正文统一裁剪（2026-12-01 立项）

### 目标

设置页只保留必要内容：主题单行、两个开关选项、代理字段、关于三行；删除分组标题、说明文字与横线；关于三行间距 10px；组间 20px；开关换成成熟样式。天气页与设置页取消整页滚动。设置页的整体布局重构留待下一轮讨论，本附录不定案。

### 减法清单

| 区域 | 删除                             | 保留                                                  |
| ---- | -------------------------------- | ----------------------------------------------------- |
| 主题 | “外观”标题、“当前主题”说明、横线 | “主题 / 子夜星图（深色）”一行                         |
| 动效 | “动效”标题、说明、横线、行内说明 | “减少动效” + 开关                                     |
| 网络 | “网络”标题、说明、横线、行内说明 | “使用代理服务器” + 开关；代理服务器字段（含占位提示） |
| 关于 | “版本与数据来源”说明             | “关于”标题 + 横线；版本 / 数据来源 / 字体三行         |

- 当前只有一个主题，不设计主题选择器；以后出现第二个主题再设计这一块。
- 不改变网络行为，不删除代理服务器字段。
- “关于”是唯一保留 20/600 标题 + 横线的分区例外；其余分组标题、说明、横线全部删除。

### 间距

- 页头横线到主题块 = 20px（内容区顶 10 + 补 10）。
- 组内文字盒间距 = `layout.drawer_box_gap`（10）；关于三行、两个开关行、代理字段与开关之间均为 10。
- 组间 = `layout.page_box_gap`（20）：主题组 → 偏好组、偏好组 → 关于组。
- 关于标题文字盒底向下 10px 画 2px 通栏横线；横线到第一行文字盒顶 10px。
- 行盒不再在行高里加 `spacing.lg`。
- 尾签前为浮动间隔，最小 20px；尾签距抽屉底 20px；空间不足时落到最小间隔，整页内容超出抽屉内容底由 Ui 裁剪，不穿过面板。

### 块盒子化（用户确认）

```text
页头横线
[20]
主题块：主题盒 / 子夜星图盒，行高 = 两盒最大值，盒中线对齐
[20]
减少动效块：标题盒 / 开关盒，行高 = 两盒最大值，盒中线对齐
[20]
使用代理服务器块
  第一行：标题盒 / 开关盒，行高 = 两盒最大值，盒中线对齐
  [10]
  第二行：代理服务器标签盒
  [5]
  第三行：输入盒
[20]
关于：20/600 标题盒
[10]
2px 通栏横线
[10]
版本块：版本盒 / 值盒，行高 = 两盒最大值，盒中线对齐
[10]
数据来源块：数据来源盒 / Open-Meteo 盒，行高 = 两盒最大值，盒中线对齐；无图标
[10]
字体块：字体盒 / 值盒，行高 = 两盒最大值，盒中线对齐
[浮动间隔，最小 20]
天宫时计块：右对齐，距抽屉底 20
```

- 所有“取最高盒子”都是 `行高 = max(子盒高)`；盒子中线对中线，允许不同字号的基线不同。
- 数据来源删除云图标与“（免费天气接口）”，值只留 `Open-Meteo`。
- 字体值英文用半角 `(OFL)`，避免全角 `）` 自带的约 8px 右侧留白。
- 关于是唯一保留 20/600 标题 + 横线的分区例外；横线厚度 2px，新增 `settings_rule_h=2`。
- 所有抽屉正文统一裁到抽屉内容区（`pages/mod.rs`），不止设置页；Foreground 搜索弹层/背光/tooltip 属独立层，不在正文裁剪内。
- 设置页无 ScrollArea；高度不足按下方跌落阶梯撤行，不滚动、不压缩行高。

### 设置页高度跌落

- 所有档位由实测块高与 token 现算，不写死高度阈值。
- 顺序：完整 → 撤“关于”标题（保留 2px 横线，删除标题与横线间 10px）→ 撤“字体”（连同行前 10px）→ 撤“数据来源”（连同行前 10px）→ 只剩横线 + 版本 + 尾签。
- 第 0–3 档尾签前浮动间隔最小 20px；第 4 档从 20px 按 `settings_degrade_gap_step`（1px）逐级降到 `drawer_box_gap`（10px），到 10px 仍放不下就停止。
- “关于”标题撤掉后，代理字段到横线的 20px 组间隔保留；横线到版本仍 10px。
- 横线顶部按物理相位修正：`natural = 标题盒 + 10`；`phase = frac(natural × ppp)`；`offset = (phase − round(phase)) / ppp`；横线画在块顶 + offset，不改变块高与成本；不使用 0.5 补偿 token。
- 版本、2px 横线、尾签是最终保底，不撤；尾签仍右对齐、距抽屉内容底 20px。

```text
完整：关于标题 → 10 → 横线 → 10 → 版本 → 10 → 数据来源 → 10 → 字体 → 浮动≥20 → 尾签
1档：横线 → 10 → 版本 → 10 → 数据来源 → 10 → 字体 → 浮动≥20 → 尾签
2档：横线 → 10 → 版本 → 10 → 数据来源 → 浮动≥20 → 尾签
3档：横线 → 10 → 版本 → 浮动≥20 → 尾签
4档：横线 → 10 → 版本 → 浮动 20→10 → 尾签
```

### 去滚动与统一裁剪

- 天气页删除 `ScrollArea`；删除 UI 错误行（含“更新失败/上次数据/截断 hover”），失败只写日志并保留旧值；加载 / 空态 / 极端高度溢出不另做处理，等真窗走查暴露后再修。
- 设置页删除 `ScrollArea`，内容直接按盒堆叠；溢出等真窗走查后再处理。
- `pages/mod.rs` 的 `content.show` 内统一执行 `body.set_clip_rect(body.clip_rect().intersect(body.max_rect()))`，所有抽屉页正文共用一个越界规则；设置页局部裁剪切掉。
- 天气/设置因此从“溢出”改为“超出抽屉内容区即消失”；Foreground 搜索弹层、背光、tooltip 不受正文裁剪影响。
- UI_SHOT 探针在五页截图阶段强制 `settings_open=false`，避免上一次操作或用户手开设置污染页面截图；最后一步才单独开设置页。

### 开关

- 参考 Collection：canvas-ui `SwitchRow`（32×18、旋钮 14、内缩 2、前景反色）与 game-hud `.toggle`（56×28、旋钮 20、白钮、on 绿）。
- 保持 36×20 命中域；旋钮缩到 14（内缩 3）；轨道 1px 描边；白钮加 1px 下投影；hover 描边提亮；focus 环保留。
- on = success、off = track 语义不变；位置仍为主信号。新增 `switch_knob_pad=3`、`switch_track_border=1`。
- 开关行只有开关本体可点，整行不可点；代理字段随开关置灰（`ui.disable()` + 0.45 透明度），关闭时地址保留但不生效。
- 开关是全站共用件，闹钟页同步换样，不单独维护两套。

### 验收

- 设置页 960×720 / 960×520 / 960×480 / 960×420 / 560×420：完整档与逐档撤行符合阶梯；组内 10、组间 20；关于三行 10；2px 横线；删关于后横线顶部相位与完整档一致（125% 约上移 0.1）；数据来源仅 `Open-Meteo`；尾签右下；开关 on/off 清晰；代理关时字段置灰；整行不可点；无滚动。
- 设置页第 4 档只留横线 + 版本 + 尾签，尾签间隔按 20→10 递减，10px 为下限；到 10 仍放不下就停止，不新增行为。
- 天气页 960×720 / 960×420 真窗：无 ScrollArea、无滚动条；七日与周块隐藏按高度跌落；正文超出抽屉内容区即裁掉；失败无 UI 错误行，只保留日志/旧值；加载/空态/极端溢出不另做处理。
- `cargo fmt --check`、clippy `-D warnings`、`cargo test` 通过；测试 257 通过（app 113 + bin 1 + core 143）；网络行为不变。
- 同步 README / w.study / AGENTS / u.UI_GLOSSARY / u.UI_MAP / m.milestone 并 bump 0.6.7.1。

### 非目标

- 不重构设置页整体布局（下一轮讨论）。
- 不新增主题选择器、不改变代理逻辑、不改变开关语义。
- 不改关于三行的字号与内容。
- 不为天气页加载/空态/极端高度溢出追加新方案；等真窗走查。UI 错误行已删除，失败只留日志。
- 不为设置页内容溢出追加滚动或压缩规则；只按上述阶梯撤行。

### 状态

- 2026-12-01：立项，代码已实施（PL032.01–11）：设置减法、组内 10 / 组间 20、关于 2px 例外、数据来源去图标与括号、字体值改半角 `(OFL)`、代理字段随开关置灰、开关行仅开关可点、设置页按块盒子化、尾签右下且距抽屉底 20、设置页高度跌落（关于标题→字体→数据来源→尾签间隔 20→10）、删关于后横线顶部物理相位修正（公式现算，无 0.5 token）、所有抽屉正文统一裁到抽屉内容区（超出即消失）、天气/设置去滚动、天气 UI 错误行退役（只留日志）、UI_SHOT 关闭设置污染修复；设置页 960×720 / 960×520 / 960×480 / 960×420 / 560×420 与天气 960×720 / 960×420 已截图；测试 257 通过；文档与版本已同步为 0.6.7.1。

## 附录 PL033：闹钟页对齐倒计时与一次性快速闹钟（2026-12-02 立项）

### 目标

把闹钟页整体骨架改成倒计时页：固定头（hero + 快捷添加行）→ 独立滚动列表 → 固定 Footer。快捷添加改为纯前端入口 + 后端一次性快速倒计时，不创建闹钟卡、不影响下方闹钟列表。

### 布局

- 页头：标题“闹钟”，无副标题。
- 固定头 = Hero + 10px + 快捷添加行 + 10px；最后 10px 为固定头到滚动列表的间隔；两者都不参与滚动。
- Hero：标题“一次性快速闹钟”；高度与倒计时 hero 同一套三行几何；无倒计时时显示“没有快捷闹钟 / 响铃时间：—”，右上 Bell；有倒计时时显示“还剩” + `HH:MM:SS`，响铃行显示 target 的本地现实时间。
- Hero 行盒高固定；`HH:MM:SS` 走 `digits` 固定槽宽（数字满槽、冒号窄槽），0/1 同槽，秒跳不抖；“还剩”走中文族。
- Hero 右侧独立重置图标盒：48×48，位于内容区按 7:3 切出的右列（30%）内，水平垂直居中；比例 token `alarm_quick_hero_split_left` / `alarm_quick_hero_split_right` 仅闹钟页 Hero 读取；图标 `Icon::Refresh` 以 48px 绘制；默认灰、hover 金（`card_hover_ms`）；无目标时灰色占位不可点。
- 快捷添加行：左侧“快捷添加”，右侧 4 个固定宽度胶囊 `15分钟 / 30分钟 / 1小时 / 2小时`；胶囊宽 = 最宽文案 + 2×`spacing.sm`，高 = meta 盒 + 2×`chip_pad_y`，间距 = `spacing.sm`（8）。
- `quick_alarm_minutes` 改为 `[15, 30, 60, 120]`；文案 60/120 映射为 1小时/2小时。
- 列表：独立 `list_scroll`，只滚动闹钟卡；卡片间距 10；空列表只在高度 ≥ `empty::min_height` 时显示空态卡，无 CTA。
- Footer：字段 + 按钮，高度由字段、按钮与间距 token 现算；错误提示改为标签行右端内联“输入错误！”，不再保留恒占位错误行。

### 前后端接线

- **Core 持有 target**：`AppInterface` 增加内存 `quick_alarm_target: Arc<Mutex<Option<DateTime<Local>>>>`；不写配置、不进入 `AlarmManager`、不生成闹钟卡。
- **命令**：新增 `FrontendCommand::StartQuickAlarm { duration_secs }`；点击 15/30/60/120 分钟只发该命令，不再调用 `quick_target` / `AddAlarm`；重复点击直接覆盖 target。
- **重置**：新增 `FrontendCommand::CancelQuickAlarm` 与 `BackendEvent::QuickAlarmCancelled`；Hero 右侧 7:3 右列内的 48×48 图标点击发 Cancel，core 原子清空 target 后回推 Cancelled；bus 清空 UI，不响铃、不通知。
- **事件**：新增 `BackendEvent::QuickAlarmStarted { target }` 与 `QuickAlarmTriggered { target }`；Started 让前端显示倒计时，Triggered 让前端清空并恢复空态；Target 同时用于通知的计划时间。
- **到点触发**：复用现有闹钟调度任务，每轮 `alarm_check_ms` 检查 quick target；`now >= target` 时原子清空并只发一次 `QuickAlarmTriggered`；不重复触发。
- **前端状态**：`UiState` 增加 `quick_alarm_target: Option<DateTime<Local>>`；bus 消费 Started / Triggered。
- **响铃与通知**：bus 收到 Triggered 后复用现有 `SideEffect::PlaySound`（默认铃声）与 `SideEffect::NotifyAlarm("一次性快速闹钟", 实际时间)`；不新增平台实现。
- **一次性**：target 仅在内存；程序关闭即丢失，重启无快捷闹钟、不补响；系统睡眠后醒来若已过期，下一次调度检查触发一次。
- **页面切换/最小化**：由 core 调度任务触发，不依赖 `AlarmPage::ui` 是否绘制；下方闹钟列表完全不受影响。
- 不再新增 `source = quick / manual` 字段，不再实现 `next_quick_alarm`。

### 验收

- 布局：960×720 / 560×420 截图，固定头/滚动列表/Footer 三段清晰；Hero 占位不跳动；4 个胶囊固定宽度、间距 8；Footer 与倒计时同高结构。
- 接线：点击 15/30/60/120 后 Hero 显示“还剩 00:15:00”并逐秒降到“还剩 00:00:00”；数字等宽不抖动；响铃行显示 15/30/60/120 分钟后的本地现实时间；不新增闹钟卡。
- 重置：Hero 右侧 7:3 右列内 48×48 图标默认灰、hover 金；点击后目标清空、Hero 恢复空态，不响铃、不通知；空态图标灰色占位不可点。
- 到点：播放默认铃声 + 系统通知一次，Hero 恢复“没有快捷闹钟”；不重复、不持久化。
- 调度：切换页面、窗口最小化仍能触发；系统睡眠恢复后按过期时间补触发一次。
- `cargo fmt --check`、clippy `-D warnings`、`cargo test` 通过。

### 状态

- 2026-12-02：布局已实施（PL033.01–04）：固定头/hero/四胶囊快捷行/list_scroll/空态/Footer 内联错误；960×720 与 560×420 截图已过。
- 2026-12-02：前后端接线已实施（PL033.05–07）：core 内存 `quick_alarm_target` + `StartQuickAlarm` / `QuickAlarmStarted` / `QuickAlarmTriggered`；调度任务到点原子取走只触发一次；前端 `UiState.quick_alarm_target`、bus 默认铃声 + 系统通知、Hero 倒计时与响铃时间；快捷胶囊改发命令；测试 262 通过（app 118 + bin 1 + core 143）；clippy `-D warnings` 零警告；版本 0.6.7.3。
- 2026-12-02 修订（PL033.08）：Hero 大号行加“还剩”，数字改走 `digits` 固定槽宽（数字满槽、冒号窄槽，0/1 同槽）；行盒高仍按原三行几何固定，不按数字字体重算；新增等宽断言测试。
- 2026-12-02 修订（PL033.09）：Hero 右侧新增 48×48 重置图标（`Icon::Refresh` 48px、盒内居中、初版右缘距 Hero 右边 = `hero_pad_x`、垂直居中）；默认灰、hover 金；点击发 `CancelQuickAlarm`，core 清空目标并回推 `QuickAlarmCancelled`，不响铃、不通知；空态灰色占位不可点。
- 2026-12-02 修订（PL033.10）：Hero 内容区按 7:3 分栏（token `alarm_quick_hero_split_left/right`，仅闹钟页 Hero 读取）；48×48 重置图标从“右缘贴边”改为在右列 30% 内水平垂直居中；左列文字仍从 pad_x 起，图标 48px 不变。

## 附录 PATCH001：前后端职责收口（2026-12-02 立项）

#### 目标

1. P1 业务规则下沉：倒计时未来校验、世界候选来源分派、设置代理草稿与失败回滚。
2. P2 规则单源：天气城市、天气图标语义、农历结构化、世界时钟换算、倒计时输入解析、hero 回退。
3. P3 收口：UiState 注释口径、SetTheme 死命令、main 只读白名单、天气失败 toast 口径。

#### 基线

- HEAD `b8cddcf`（V0.6.7.3）；PATCH001 实施版本为 0.6.7.4（按提交时 HEAD 的 patch 位 +1）。

#### 决策

- 天气自动刷新调度保留 app（首帧门控与 UI 生命周期耦合），core 负责网络/重试/缓存。
- 天气失败保留应用内 toast；AGENTS 口径改为「天气页不显示错误行，失败仍弹当前城市 toast」。
- 天气城市规则：core `interface::current_weather_city` 保留给后端重试链；app 侧统一 `UiState::current_weather_city()`，跨层两份规则视为可接受边界。
- 世界候选添加：geocode 结果与内置城市同名时走内置（内置优先），避免同名自定义覆盖内置。
- 代理保存回执：`proxy_save_pending` 期间其他配置回执可能提前清 pending，概率低，接受；失败回滚以 `get_ui_preferences()` 为准。
- `lunar_info` 整串本轮保留兼容（日志/旧消费），前端改消费 `lunar_parts`；下一轮评估删除。

#### 改动（文件/函数级）

- `core/types.rs`：`TimeInfo` 增 `lunar_parts`；新增 `LunarParts { date, phase, cai_shen, position }`（serde）；`FrontendCommand` 删 `AddWorldCity`/`SetTheme`；协议注释升 v1.5。
- `core/lib.rs`：注册 `pub mod countdown_input;`。
- `core/countdown_input.rs`：新增 `parse_target_text`/`parse_time`/`next_occurrence_year`（自 app 迁入）；模块说明区分输入语法与 `settings::parse_date_text` 存储语法。
- `core/data/weather_codes.rs`：新增 `WeatherKind { Clear, Cloud, Fog, Rain, Snow, Storm }` + `kind(code)`；`WeatherData.icon` 保留 emoji 字段。
- `core/world_search.rs`：新增 `CityTime { hms, offset, day_rel, is_day }` + `city_time(tz, utc, local_date)`。
- `core/interface.rs`：`add_countdown_target` 增 `now` 校验；`add_world_city_entry` 内置优先；删 `AddWorldCity`/`SetTheme` 分发分支。
- `core/day_cache.rs`：v3 + `lunar_parts`；模板与 parts 并存（模板供 `lunar_info` 兼容）。
- `core/chinese_calendar.rs` / `time_dilation.rs`：`LunarBundle`/parts 产出与填充。
- `app/bus.rs`：`ProxyDraft`/`proxy_save_pending`；天气城市单源；UiState 注释分组。
- `app/pages/settings.rs` / `pages/mod.rs`：代理草稿与关闭沿提交。
- `app/pages/weather.rs`：删 `weather_city`；`icon_for_code` 改 core kind。
- `app/pages/world.rs`：删 `now_in_tz`/`tz_offset_*`/`day_label`/`resolve_hero`；统一 `AddWorldCityEntry`。
- `app/pages/clock.rs`：改用 `lunar_parts`。
- `app/pages/countdown.rs`：输入解析改 `countdown_input`；`validate_add` 保留。
- `app/tools/countdown.rs`：删解析，只留 `format_remaining`。
- `app/tools/clock.rs`：删 `split_lunar_info`。
- `app/window.rs`：hero/天气城市改单源。
- `app/Cargo.toml` / `Cargo.lock`：删 `chrono-tz`（lock 随 cargo 更新）。
- 测试：`interface.rs` 拒绝用例 `AddWorldCity` 改 `AddWorldCityEntry`；删 `SetTheme` 测试段；`AddCountdownTarget` 用例改未来时间。
- 文档连带：README 徽章、w.study 模块表、u.UI_GLOSSARY B1c/F7、AGENTS 白名单/天气句、m.milestone、x.progress。

#### 验证

- core 单测：过去时间拒绝、内置优先添加、`kind` 边界、`city_time` 多时区/跨日、`lunar_parts` 锚点、日缓存 v3。
- app 单测：代理草稿回滚、`TimeInfo` 构造、天气图标、世界页换算。
- `interface.rs` 拒绝用例与 `SetTheme` 测试段同步改；`AddCountdownTarget` 用例改未来时间。
- 删 `chrono-tz` 后 `cargo test --workspace` 全绿，CI 关卡 4 不受影响（core 仍依赖）。
- `pwsh rs/ci.ps1` ALL_GREEN；`ACCELWORLD_UI_SHOT` 六帧（时钟/世界/天气/设置重点）。

#### 状态

- 2026-12-02：已实施；app 117 + bin 1 + core 147 通过；版本 0.6.7.4。

## 附录 PL034：闹钟卡盒子化与重复逻辑（2026-12-03 立项/实施）

### 目标

把整张闹钟卡内部从绝对偏移改为盒子体系，加入“一次性 / 周一至周日”8 个重复圆按钮，并接通重复切换、单次删卡、启动与睡眠补提醒。

### 盒子与尺寸

- 内容盒 = 卡片 inset：左右 `alarm_row_pad_left/right` 10、上下 `alarm_row_pad_y` 10。
- 第一行标签：
  - “起床”单独一行，水平居中；字体 `section` 20（比时刻 `title` 28 小一号）。
  - 标签盒高 19.5；上 pad 10。
- 行间 `alarm_row_gap_rows` 5。
- 第二行主盒（全部同一水平中线）：
  - 开关盒：`switch_w × switch_h`（36×20），左边贴内容盒左。
  - 时刻盒：宽 = `digits::text_width("HH:MM")`（当前 71.0），高 = title 数字盒高（19.5）；左 = 开关盒右 + `alarm_row_gap_switch_time` 5。
  - 8 个圆按钮：时刻盒右 + `alarm_row_gap_time_repeat` 5 起，到删除盒左 − `alarm_row_gap_label_delete` 5 止；均分该区间，间距 `alarm_repeat_gap` 5。
  - 删除盒：`alarm_row_delete_size` 16×16（图标盒与图标同 16），右边贴内容盒右。
- 当前 336 卡片宽下：按钮区间 178px，扣 7×5 间距后单个圆 **17.875px**；字体 `meta` 12（文字盒 11.5）。
- 卡片高 = 10 + 19.5 + 5 + 20 + 10 = 64.5。
- 调试盒线框已全部移除。

### 与旧绝对偏移的差异

- 删除旧 `left+32 / left+82 / left+140 / right−44 / right−20 / 12`。
- 左右 pad 统一 10；第二行项目间距全部 5；8 圆按钮间距 5。
- 标签文本不再拼“· 一次”，重复信息由 8 个圆按钮承担。
- 卡片高度 64.5；列表行距不变。

### 状态

- 2026-12-03：布局已实施：`alarm_row_boxes` + `AlarmRowMetrics`；第一行标签居中、第二行主盒与 8 圆按钮；全部布局盒中线对齐；新增 `alarm_row_boxes_follow_tokens` 测试；UI_SHOT 闹钟页截图已过。
- 2026-12-03：逻辑已实施：圆按钮切换 `repeat_days` 并 `ReplaceAlarm`；循环→单次刷新 `created_at`；单次正常触发删卡、循环保留；`last_run_at` 持久化，进程就绪后 5s 检查错过，单次删卡/循环保留；循环只补当天错过的星期，不跨日；睡眠唤醒按同一窗口补普通闹钟；列表视口不足一行时整块不画（照倒计时跌落）；测试 269 通过（app 118 + bin 1 + core 150）。

## 附录 PATCH002：盒型修正与布局 token 化（时钟/世界/天气/设置/闹钟，2026-12-03 立项/实施）

#### 背景

- `clock_metrics` 把 Barlow 数字（hero/real）的盒高按 MiSans `h_latin` 估算：
  `readout_hero_md` 48 档 `h_latin=36.5`、`h_digit=34.0`，读数区多算 2.5px，
  星盘 B3 被少分 2.5px；`draw_readout` 实际按 `Digits` 绘制，预留/实际不一致。
- `rate_strip` 同类：`×N`/`1×`/`365×` 是 MiSans 文本，却套 Barlow `Digits` 盒型；
  `height()`/`tick_row_h` 用 `latin` 手算，行高与基线错位。

#### 决策

- `clock_metrics` 统一走 `text_metrics::height()`：hero/real 用 `InkKind::Digits`，
  标签用 `Cjk`，`天` 用 section `Cjk`。
- `rate_strip` 的 MiSans 文本用 `InkKind::Latin`；`height(ctx)` 走
  `text_metrics::height()`，不再直接查 `font_profile`。
- 字号断点 token 命名与字号档后缀一一对应：
  `readout_breakpoint_lg/md/sm/xs` ↔ `readout_hero_lg/md/sm/xs`。
- 页头/读数间距 token 命名：`clock_header_*`、`readout_*`。
- 倒计时页脚 4:6 永久豁免（抽屉定宽；全宽按比例放大更差）；配套数值不再要求 token。
  豁免已登记「审计观察项豁免定案清单」永久表 2026-12-03 行。

#### 改动

- `rs/config/static/ui.json`：新增
  `clock_header_left_pad/gap/right_pad/two_line_min_h/dot_left/dot_radius/yi_ji_gap/tooltip_gap`；
  `readout_breakpoint_lg/md/sm/xs`；`readout_day_gap/center_gap/date_time_gap/min_avail_w`。
- `pages/clock.rs`：`clock_metrics(ctx, ...)` 用 `text_metrics` + `Digits`；断点/页头/读数
  全部读 token；新增 `readout_height_uses_digit_boxes` 测试。
- `widgets/rate_strip.rs`：`height(ctx)` 走 `text_metrics`；`×N`/`1×`/`365×` 用 `Latin`；
  测试改传 `Context`。
- `pages/countdown.rs`：4:6 处加永久豁免注释（数值不改）。

#### 验证

- `cargo test --workspace`：app 119 + bin 1 + core 150 = 270；clippy `-D warnings`。
- `pwsh rs/ci.ps1` ALL_GREEN。
- `ACCELWORLD_UI_SHOT` 时钟页截图：读数区标签/数值间距回到 token 值，星盘高度回收 2.5px。

#### 状态

- 2026-12-03：已全部收口；PATCH002.23 补滚动条可见/可拖与闹钟矮高度跌落；版本 0.6.7.7。
- 2026-12-04：PATCH002.24 补 toast 形式收口与严格文字盒（见下节补充）。

#### 补充（2026-12-03）：世界/天气/设置/闹钟盒型收口

- 焦点环试验：`card_focus_size` 24→14；世界页 pin/删除、倒计时删除环等于图标盒；其他焦点环未动，待逐项走查。
- 世界 B2：`row2_h = max(walk_h, day_h)`，图标/焦点盒行内居中；城市行 64.5→59.5，第二行 24→19.5。
- 天气 B3：`week_metrics` 与 `draw_week` 均 `row_h = text_h`（11.5）；图标盒独立取 `weather_week_icon_size`（12）居中；7 天高度求解少 3.5px，折线多 3.5px。
- 天气 B8：日期注释改“槽内居中”，绘制不变。
- 设置开关行：`switch_row_h = body_h`（15.5）；36×20 开关垂直居中，上下各溢出 2.25，不裁切；两行共省 9px。
- 闹钟行高：每张卡一份 `AlarmRowMetrics`；`main_h = max(time_h, switch_h, delete_size) = 20`，`row_height` 64.5；开关/删除/8 圆按钮按主行中线居中。
- 闹钟矮高度与滚动条：抽屉正文裁剪右扩 `scroll_bar_gap + scroll_bar_w + scroll_thumb_hit_pad_x`，金色浮钮回到卡右→抽屉右间隔正中且命中域可拖拽；新增 `alarm_row_height`，`list_rect.height() + list_visible_eps >= row_h` 才画列表，不足一行整块不画；560×420 UI_SHOT 验证 Hero/快捷行/Footer 完整、卡片不穿页脚。
- 闹钟长标签：标签盒先限内容宽，`text_fit::fit` 截断并重新居中；hover 全文；删除 `truncate_to_width`。
- 4:6 token：新增 `countdown_footer_name_ratio/time_ratio` 与 `alarm_footer_label_ratio/time_ratio`（0.4/0.6），倒计时/闹钟独立；闹钟页脚删除 `.max(80)`。
- 比例豁免：闹钟 hero 7:3、页脚 4:6，倒计时 4:6、天气三列均分统一登记永久豁免。
- 其他 token：卡片边框 `card_border`；删除/快捷焦点 `alarm_delete_focus_*` / `alarm_quick_focus_stroke`；快捷行 `chip_label_gap`（10）。
- token 隔离补丁：焦点环按卡/闹钟删除/闹钟快捷拆开；天气首块新增 `weather_block_pad_y`，不再借 `hero_pad_y`；新增 4 个 token。
- T9 收口：`scroll_thumb_hit_pad_x=6`；O4 定案不做（文档参考用途，不加测试）。
- 文档公式化：D1–D5 与 UI 文档共 31 处统一为“公式 + 当前值”；额外修正盘下读数 `h_latin`→`h_digit`；O4 用户定案不做（文档为参考，不为数字加测试）。
- B1/B4 收口：toast 正文改为 `行数 × meta CJK 11.5` + `line_height` 同步；field 原生行高从 12 改 `text_metrics` 11.5。
- T2–T8 token 化：抽屉/页头/坞/toast/主按钮/倍率条共 61 个独立 token；同值不同义分开，T8 随 B4 收口。
- 验证：`pwsh rs/ci.ps1` ALL_GREEN；测试 270（app 119 + bin 1 + core 150）；UI_SHOT 六帧 ok（960×720）；补充 560×420 闹钟页跌落截图 ok。

#### 补充（2026-12-04）：toast 形式与严格文字盒（PATCH002.24）

- 卡内边距拆轴：上 10 / 下 10 / 左右 12；标题→正文 5；正文行间 3；token 改为 `toast_pad_x` / `toast_pad_top` / `toast_pad_bottom` + `toast_line_gap`，删除 `toast_inner_margin` / `toast_close_reserve` / `toast_close_box` / `toast_close_icon`。
- 正文断行仍借 egui `LayoutJob.wrap` 取逐行文本，但不再用 `line_height` 排版：逐行建 11.5 文字盒，按 `text_ink::top_for_bottom` 盒底对齐；行距 3；字墨下探不裁切。
- 删除关闭键，TTL 4000→5000ms；卡高 = 上 10 + 标题 15.5 + 5 + 正文（行数×11.5 + (行数−1)×3）+ 下 10。
- 验证：ci ALL_GREEN 270 测试；UI_SHOT 960×720 toast 右上各 20、卡高 85px，无关闭键。

#### 收口

- PATCH002 原清单 30 条全部收口：D1–D5、B1–B10、T1–T9、O1–O6；O4 用户定案不做（文档参考用途，不为数字加测试）。
- 焦点环 24→14 为试验值，逐项走查后再定最终处理；其他焦点环未动。

---

## 附录 A014：全量代码审计报告（第 14 轮，2026-12-04）

> 范围：`rs/crates/accel-core/src` 全部源文件、`rs/crates/accel-app/src` 全部源文件、`rs/config/static/*.json`、Cargo/build/CI，以及 README/AGENTS/w.study/u.UI_*/m.milestone 等正式文档；排除 `rs/target/`、`.archived/`、`.temp/`、第三方依赖。
> 基线：HEAD `11d9be0`（V0.6.7.7）；上轮 A013 修复提交 `f7c5ece`（V0.6.6.6）。
> 方式：core / pages / widgets+theme / infra+config+docs 四路只读全文通读；主会话做 A013 回归复核、跨组去重与高严重度亲核。未修改业务代码。
> 机器验证：审计时同一棵树 270 测试；FIX014 修复后 275（app 124 + bin 1 + core 150）。
> 观察项：2026-12-04 已全部归拢（直接修 11 项 + 条件/永久豁免，见豁免表与 `x.progress.md` FIX014.24–.34）。
> 2026-12-04 用户裁决：P2-1 天数槽永久豁免（不承认 4 位天数）；P2-6 极端日期/时长永久豁免（正常 UI 不可达）；P3-3 世界长地名条件豁免（无完整长地名清单不做适配）；P3-12 每帧克隆条件豁免（列表规模/帧时间触发）；FIX014 其余 19 项已完成。
> 状态：✅ 收口（FIX014 30/30 完成；.1/.6 永久豁免、.10/.19 条件豁免；12 条观察项已归拢）。

### 零、上轮 A013（FIX013.01–38）修复复核

| 上轮条目                  | 现状            | 证据                                                                                          |
| ------------------------- | --------------- | --------------------------------------------------------------------------------------------- |
| P1-1 最小化后 logic 停摆  | ✅ 完整         | `window.rs:136-140` logic 心跳；`:456,594,739` 补 `Minimized(false)`；`:763-768` 纯函数与测试 |
| P2-1 农历年锚点           | ✅ 在位         | `chinese_calendar.rs:230-270` 三年轮；`:499-514` 腊八/除夕测试                                |
| P2-2 假期跨度去重         | ✅ 在位         | `chinese_calendar.rs:205-224`；`:517-545` 测试                                                |
| P2-3 2027 节假日与告警    | ⚠️ 部分         | 2027 数据与当年+次年告警在位；`OnceLock` 长驻跨年不再告警（P3-13）                            |
| P2-4 旧倒计时复活         | ✅ 在位         | `settings.rs:178,485-522` 旧键忽略                                                            |
| P2-5 旧天气缓存           | ✅ 在位         | `weather.rs:767-807` 读失败逐级 debug                                                         |
| P2-6 geocoding 缓存       | ✅ 在位         | `interface.rs:460-469`；`world_search.rs:917-929`                                             |
| P2-7 世界城市库失败       | ⚠️ 部分         | 初始化/事务已修；运行期读取失败仍静默、任意错误即整库重建（P2-7）                             |
| P2-8 天气重试链随 hero    | ✅ 主体         | `interface.rs:788-927` epoch + hero 复核；`:2237-2260` 测试                                   |
| P2-9 关闭/退出能力判断    | ⚠️ Windows 完整 | `window.rs:477-499`；`hotkey.rs:77-81`；非 Windows 桩缺 `has_quit`（P2-3）                    |
| P2-10 最大化重启尺寸      | ✅ 在位         | `window.rs:504-525,770-779`；`:1491-1498` 测试                                                |
| P2-11 多显示器坐标        | ✅ 同 DPI       | `window.rs:858-889` + `:1594-1609`；跨 DPI 见参考项                                           |
| P2-12 热键测试非 hermetic | ✅ 永久豁免     | `hotkey.rs:151-164`                                                                           |
| P2-13 时钟页头重叠        | ✅ 在位         | `pages/clock.rs:284-306,1500-1518`                                                            |
| P2-14 光晕 quad 越界      | ✅ 在位         | `ring_glow.rs:188-202,218-221,689-703`                                                        |
| P2-15 世界搜索回车        | ✅ 在位         | `pages/world.rs:677-681`（无回归测试）                                                        |
| P2-16 闹钟添加失败        | ⚠️ 部分         | 预检/错误行在位；具体原因仍隐藏、发送即清草稿（P3-6）                                         |
| P3-1 配置死键/版本        | ⚠️ 部分         | 主体已清；`design`/spacing/readout 双套仍有残余（P3-7）                                       |
| P3-2 死代码族             | ⚠️ 扩大         | 新增 `set_enabled`、`apply_rate`、`timezones`、图标/文本 helper 等（P3-9）                    |
| P3-3 文档漂移             | ⚠️ 部分         | 见 P3-15                                                                                      |
| P3-4 注释/说明区          | ⚠️ 部分         | 见 P3-8                                                                                       |
| P3-5 闹钟装载/状态        | ✅ 在位         | 过期重开刷新排期；非法 created_at/重复 id 仍按永久豁免                                        |
| P3-6 日缓存/SetRate       | ✅ 在位         | `day_cache.rs:36-77`；`time_dilation.rs:107-113`                                              |
| P3-7 天气代理链路         | ✅ 在位         | `weather.rs:400-454,613-671`                                                                  |
| P3-8 IO/路径              | ✅ 永久豁免     | `z.plan:213`                                                                                  |
| P3-9 事件/生命周期        | ✅ 主体         | 搜索任务可 abort；hero/SQLite 残余按豁免                                                      |
| P3-10 探针/测试卫生       | ⚠️ 部分         | 新增测试缺口与探针副作用（P3-10）                                                             |
| P3-11 隐藏绘制/性能       | ✅ 主体         | 隐藏停绘 + DDL `user_version`；365× 条件豁免                                                  |
| P3-12 防御性 panic        | ✅ 永久豁免     | `z.plan:214`                                                                                  |
| P3-13 功能/文档口径       | ⚠️ 部分         | 铃声、天气 toast 文档（P3-15）                                                                |
| P3-14 倒计时窄窗          | ⚠️ 部分         | 空态 CTA 无高度门控（P3-5）                                                                   |
| P3-15 世界长文本          | ⚠️ 部分         | 行标题/候选仍可溢出（P3-3）                                                                   |
| P3-16 GPU alpha           | ✅ 在位         | `ring_glow.rs:311,373,438`；`clock.rs:950,1152`                                               |
| P3-17 倍率条键盘落盘      | ✅ 在位         | `rate_strip.rs:166-210,355-357`                                                               |
| P3-18 间距 token 双源     | ✅ 在位         | `box_stack.rs:5-7`；`alarm.rs:99-105`                                                         |
| P3-19 焦点可见性          | ⚠️ 条件豁免     | toast 关闭键已删；`list_scroll` 浮钮等残余                                                    |

### 一、P0–P3 修复清单

**P0：无。P1：无。P2：7 条（P2-1/P2-6 已永久豁免）。P3：15 组（P3-3 条件豁免）。**

#### P2

| #    | 文件:行号                                                                                                              | 类型    | 描述                                                                                                                                                                                                                                                                                     | 建议                                                                                                                                        | 性质                        | 影响面                               |
| ---- | ---------------------------------------------------------------------------------------------------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- | ------------------------------------ |
| P2-1 | `pages/clock.rs:1265-1274,1389-1396`；`pages/countdown.rs:526-529,648-655,764-765,909-916`；`tools/countdown.rs:15-21` | 1/2/11  | 固定三位天数槽溢出：`custom_day` 可返回 4 位以上，时钟 `w_num` 按 `"000"`、`format!("{day:03}")` 实际 4 位居中绘制，向两侧压“第/天”；倒计时 2030 年目标约 1200 天即 4 位，向左压“还剩”。365× 下约 2.7 个真实日到第 1000 天                                                               | 天数槽按当前位数动态取 `text_width`，同步 `day_w/left_avail/value_left`；补第 999/1000 天与 2030 目标测试                                   | 新增（时钟）/遗留（倒计时） | 时钟读数 / 倒计时                    |
| P2-2 | `widgets/toast.rs:110-123,170-188`                                                                                     | 1/2     | toast 正文只设 `wrap.max_width`，未设 `break_anywhere`；epaint 在无断点处会越过 wrap 宽度，逐行绘制也无水平裁剪。天气失败 reason 含 reqwest URL/路径时可画出卡片                                                                                                                         | `wrap.break_anywhere = true`，或行绘制加水平裁剪 + 省略/hover；补长 URL/空正文/恰好一行测试                                                 | 新增                        | toast                                |
| P2-3 | `platform/mod.rs:52-62`；`window.rs:484`                                                                               | 6/11/12 | 非 Windows 桩 `HotkeyHandles` 缺 `has_quit()`，`window.rs` 无条件调用；非 Windows 目标编译失败，违反“同接口零分叉”                                                                                                                                                                       | 桩补 `pub fn has_quit(&self) -> bool { false }`；跨平台 CI 加非 Windows `cargo check`                                                       | 新增                        | 跨平台构建 / CI                      |
| P2-4 | `window.rs:508-529,533`；`bus.rs:268-270,553-577`                                                                      | 1/8/13  | 退出时先发 `SetWindowGeometry`，再 `save_ack=false` + `SaveNow`；几何命令的 `ConfigSaved` 可先到并把 `save_ack` 置真，`exit_ready` 提前放行，慢盘/AV 下 SaveNow 可能被 runtime drop 取消（需慢盘验证）                                                                                   | SaveNow 增加专用回执标识/命令序号，只有该回执或超时才放行；补“仅几何回执不提前放行”测试                                                     | 新增                        | 配置保存 / 退出可靠性                |
| P2-5 | `interface.rs:648-658,259-265,741-744,947-987`；`settings.rs:283-291`；`file_io.rs:108-127`                            | 8/1/13  | 调度任务在补提醒时 `save_config_now()`，与主循环 ApplyRate/AddAlarm/…/SaveNow 并发 load-modify-save，无配置写锁；可把旧 world_pins/hero/代理/倒计时/几何整体写回；`{pid}.tmp` 同进程共享可互相覆盖或 rename 失败并误弹“配置保存失败”                                                     | AppInterface 增加配置 IO 互斥（覆盖 load-modify-save 全程），或调度任务改发保存命令；tmp 加自增 nonce；补并发测试                           | 新增                        | 配置体系 / 闹钟 / 世界 / 天气 / 几何 |
| P2-6 | `alarm.rs:209-218,223-232,236-266,284,519-535,602-645`；`interface.rs:314-330`                                         | 1/2     | `scheduled_at` 的 `date += Duration::days(1)` 在 `created_at=9999-12-31` 且时间不晚于创建时分会溢出 panic；启动装载可直接崩溃；`start_quick_alarm` 的 `now + Duration::seconds(i64::MAX)` 同类。A013 只豁免非法 created_at 字符串                                                        | `checked_add_days`/`succ_opt`，失败返 None 并按数据异常禁用/拒绝；快速闹钟钳制上限；补 9999/超大 duration 测试                              | 新增                        | 闹钟 / 启动 / 配置容错               |
| P2-7 | `world_search.rs:319-345,395-408,423-455,348-392,457-537`；`interface.rs:456-458,190-198,242-251`                      | 2/8/13  | `cached/custom_cities` 用 `.ok()?`/空集合吞 open/prepare/query 错误，`ConfigSaved` 后 bus 用空快照覆盖自定义城市；`ensure_seed_db` 把 `sync_seed_table` 任意错误当损坏并 `remove_file+rename` 重建，自定义城市丢失仅 warn；`store_candidates` 逐条 execute 错误被忽略；无 `busy_timeout` | 读路径返 `Result` 或区分空/失败并 error；连接设 `busy_timeout`；仅 `NOTADB/CORRUPT` 重建并备份 custom；DB 失败保留旧快照；补锁库/损坏库测试 | 遗留 + 新增                 | 世界 / 天气 / 配置一致性             |

#### P3

| #     | 文件:行号                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | 类型     | 描述与建议                                                                                                                                                                                                                                                                                                                                                                                                           | 性质              | 影响面                    |
| ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------- | ------------------------- |
| P3-1  | `widgets/toast.rs:55,73,127-130,151-169`；`ui.json:291-296`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | 1/3      | toast 残余：`toast_step=120`，6 行正文卡高 124.5 即叠压；标题只裁不省略；窄窗 `<600` 宽度按 `视口−32`、右边距 20，实际左 12/右 20 不对称。建议动态步距/限行、标题 `text_fit`+hover、窄窗按 `2×margin` 或 `inset=40`                                                                                                                                                                                                  | 新增/遗留观察升级 | toast                     |
| P3-2  | `pages/weather.rs:150-155,369-372`；`pages/world.rs:429,499,873,959`；`pages/settings.rs:245`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | 1/6      | InkKind/字体族配对残余：天气 Barlow 数值按 `Mixed` 预留 15.5、实际 digit 盒 11.5；世界英文名/时区偏移用 MiSans 却按 `Cjk`；设置版本行 MiSans 套 `Digits`。按“Barlow 数字→Digits、MiSans 英文→Latin、中文→Cjk”统一并补盒型配对测试                                                                                                                                                                                    | 新增              | 天气/世界/设置            |
| P3-3  | `pages/world.rs:402-437,796-881,929-981,1041-1047`；`interface.rs:1042-1051`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | 1/2/13   | 世界长文本与结果提交：城市行第一行整组不 fit、搜索候选标题原样绘制、第二行 admin1 缺失时仍可溢出；点选后立即清空弹层，而后端非法城市只 warn 不发事件。建议标题/整行 fit、错误行 hover 全文、保留弹层到回执或前端同规则预检                                                                                                                                                                                           | 遗留+新增         | 世界抽屉                  |
| P3-4  | `pages/weather.rs:307-347`；`pages/weather.rs:209-230`；`pages/settings.rs:67-101`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | 1/2      | 天气城市/英文名/描述 `text_fit` 丢弃 `truncated`，无 hover 全文；`weather/settings` 高度求解在 `gap_step<=0` 时 release 下会死循环（weather 仅 `debug_assert`）。建议保留截断标记并挂 hover，读取 step 后校验正数                                                                                                                                                                                                    | 新增              | 天气/设置                 |
| P3-5  | `pages/countdown.rs:250-275`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | 1/2      | 倒计时矮高度空态 CTA 无门控：只要 `list_rect > 0.5` 就画 CTA，未要求 `cta_h + gap`，极矮时 CTA 顶部被裁；有目标不足一行时列表整块隐藏且无“窗口过矮”提示。建议 CTA 增加 `list_rect.height() >= cta_h + gap` 门控，并补 560×420/更矮截图                                                                                                                                                                               | 遗留              | 倒计时页                  |
| P3-6  | `pages/alarm.rs:927-955,938,957-978`；`pages/alarm.rs:593-595,633-640`；`pages/alarm.rs:159-161`；`pages/alarm.rs:234-235`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 13/1/3/6 | 闹钟残余：添加失败原因仍不可见（界面恒“输入错误！”，具体格式/上限/重复只进日志）；发送后立即清空草稿，后端拒绝会丢输入；主行 `center_y` 用 `main_h=m.time_h`（19.5）而行高取 max（20），开关/删除/8 圆钮相对行盒中线高 0.25px；列表脉冲写死 `0.55+0.45` 未用 `list_pulse_base/span`；`missed_since` 注释称“回看 7 天”但只补当天。建议显示具体 err、草稿等 `AlarmsChanged` 确认后再清、`main_h=max`、接 token、改注释 | 遗留+新增         | 闹钟 footer / 卡          |
| P3-7  | `ui.json:2,194-200,434-443`；`theme.rs:259-264,471-481`；`window.rs:113-119`；`weather.rs:503-518`；`settings.rs:192-231`；`bus.rs:553-577`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | 3/12/8   | 配置卫生：`design` 零读取、`spacing.md/lg/xl` 仅测试、`theme::spacing` 零生产、readout 双套字号无一致性锚定；启动补提醒固定 5s 未入 base；天气 `Duration::from_secs_f64` 无 max/有限性校验；代理 `proxy_save_pending` 是布尔，任意 `ConfigSaved` 会回滚草稿。建议删/接线死键、补 token 守卫、代理 pending 改命令序号                                                                                                 | 遗留+新增         | 配置体系 / 天气 / 设置    |
| P3-8  | `pages/mod.rs:61-62,323`；`pages/weather.rs:283,772`；`pages/world.rs:1057,1059`；`pages/alarm.rs:983,938`；`pages/countdown.rs:2`；`tools/motion.rs:45-48`；`page_header.rs:113`；`primary_button.rs:83`；`empty.rs:6,15`；`digits.rs:124`；`theme.rs:266,380`；`widgets/mod.rs:2`；`scroll_kit.rs:121`；`ring_glow.rs:713`；`font_profile.rs:306`；`toast.rs:54`；`bus.rs:309`；`window.rs:3,29,1742`；`logging.rs:77`；`hotkey.rs:20`；`Cargo.toml:41`；`bus.rs:4-11`；core `lib.rs:21-31`、`types.rs:264-275`、`interface.rs:1301,185`、`alarm.rs:234-235,537-539`、`chinese_calendar.rs:396`、`data/timezones.rs:51`、`weather.rs:262-268` | 6        | 注释/说明区/import 失实族：字号/按钮字号/empty 防抖/digits 盒底/motion ms/模块清单/消费方/toast “88”/bus 淡出/window 标题去版本/logging 文件名/hotkey 日志承诺/Cargo serde_json 说明/import 顺序/core 四表/协议变体数/两年轮/天气中段 use 等与现树不符。逐处订正，`use` 上提，模块清单与协议计数用 `rg` 对账                                                                                                         | 遗留+新增         | 文档 / 维护               |
| P3-9  | `alarm.rs:537-548,80-90`；`interface.rs:185-193,129-131`；`data/timezones.rs:20-24`；`settings.rs:17,52`；`tools/alarm_text.rs:9-30,38`；`pages/countdown.rs:85-94`；`theme.rs:258-264`；`icons.rs:34-70`                                                                                                                                                                                                                                                                                                                                                                                                                                       | 5/11     | 死代码/未接线：`AlarmManager::set_enabled`（PL034 删卡后无生产调用，文档仍称调度专用）、`apply_rate` 与总线 ApplyRate 重叠、`data::timezones` 整模块仅测试、`CountdownTarget/UserConfig` 的 `Deserialize` derive 未用、`get_version` 仅测试、`format_repeat_display/format_sound_button_name/truncate_chars/next_target`、`theme::spacing`、11 个 Icon 变体零生产。删除或按 A013 P3-2 登记保留理由 + 可失败锚定      | 遗留+新增         | 代码卫生                  |
| P3-10 | `interface.rs:2327-2331`；`settings.rs:325,543`；`file_io.rs:173`；`weather.rs:1240`；`notify.rs:67-72`；`bus.rs:768-769`；`window.rs:1633-1641,1667`；`main.rs:33`；`window.rs:508-525,1114-1115`                                                                                                                                                                                                                                                                                                                                                                                                                                              | 10/6     | 测试/探针卫生：core 多处系统 `%TEMP%`、interface 测试日缓存未注入、`mixer_handle_reuse` 尝试开音频；`notify` 测试真实弹系统通知；`bus` 测试假定 Windows 绝对路径；window 临时配置仍固定 exe WorldSearch；FPS 探针退出会写窗口几何（“正常模式零影响”不成立）；PL034 睡眠/启动补提醒、Toggle/CancelQuickAlarm 缺总线级测试                                                                                             | 遗留+新增         | 测试 / CI                 |
| P3-11 | `logging.rs:14-15,80,87`；`main.rs:22-27`；`window.rs:601`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 9/10/13  | `WorkerGuard` 放在静态 `OnceLock`，Rust 静态不 drop，退出冲刷语义不成立；`main` 返回、`process::exit(1)`、`ForceExit` 时尾部日志可能丢失。guard 放 `main/run` 局部作用域或提供 `logging::shutdown()`，所有 `process::exit` 前调用                                                                                                                                                                                    | 新增              | 日志                      |
| P3-12 | `pages/alarm.rs:148,156`；`pages/clock.rs:122,102-103`；`pages/countdown.rs:110-114,141,1072`；`pages/world.rs:43,77-81,109,396,402`；`pages/weather.rs:35-36,419,432,461,573,618-628`；`theme.rs:24-25`；`digits.rs:79-82,96-119`                                                                                                                                                                                                                                                                                                                                                                                                              | 9        | 每帧克隆/重复度量：`state.alarms.clone()`、`state.time.clone()`、倒计时/世界列表克隆、天气 Vec、世界 `city_row_height` 行循环重算；`theme::color32_at` 每帧 `format!` 键；`digits` 每次 layout “0”。当前数据量小，属可避免分配。度量提到循环外、借用不克隆、缓存键改元组                                                                                                                                             | 新增/观察         | 性能                      |
| P3-13 | `interface.rs:897-926,749-768`；`chinese_calendar.rs:120-137,199-201,244-250`；`world_search.rs:348-392,319-345`；`interface.rs:150-155,976-988,1082-1094`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 8/10/12  | 核心生命周期/数据：天气重试 sleep 任务持有 `cmd_tx/Arc` 最长 600s，未纳入 Quit abort；主循环消费 RefreshWeather 不复核 hero/epoch（通道满载时旧重试可开旧城）；holidays `OnceLock` 长驻跨年不再告警，2028+ 仅三日固定兜底；geocode 缓存无 TTL、`fetched_at` 只写、query 无上限；注入 Clock 未贯穿 Tick/Toggle/AddCountdown/save                                                                                      | 新增/遗留         | 天气 / 农历 / 世界 / 测试 |
| P3-14 | `theme.rs:298-301,27-33`；`rate_strip.rs:57-59,192-206`；`slider.rs:5-8`；`text_fit.rs:23-29`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | 2/13     | 主题/控件残余：token 缓存锁中毒 `expect` 与 text_metrics 恢复策略不一致；颜色缺键/非法 hex 静默回落；rate_strip 宽 <220 溢出、切页后键盘 pending 不提交；`ratio_to_rate` 的 `max<=min` 会 panic；`text_fit` 的 `max_w<=0` 仍返回“…”                                                                                                                                                                                  | 新增/遗留观察     | 主题/控件                 |
| P3-15 | `u.UI_GLOSSARY.md:455`；`u.UI_MAP.html:4290,4295,4310,4320,4326`；`README.md:36,86,163`；`w.study.md:125`；`u.UI_GLOSSARY.md:224`；`u.UI_MAP.html:2798`；`README.md:38`；`w.study.md:23`；`w.study.md:60`；`README.md:106-110`；`x.progress.md` 的 FIX013/PL034/PATCH002 组头；`z.plan.md:3661`；`m.milestone.md:29,672`                                                                                                                                                                                                                                                                                                                        | 6        | 文档口径/计数漂移：toast 动效表仍写 4000ms，且列已删 `press_ms/alarm_pulse_ms`、抽屉弹簧口径相反；README/w.study/u 文档仍写“天气失败只写日志”，实际当前城市会弹 toast；README/w.study 仍宣称“预设/自定义铃声”但 UI 无入口；`w.study` 仍写已删 `tools/clock`、README 漏 `rs/data/`；`x.progress` 组头仍 23/23、PL034 1/1、FIX013 37 条；`m.milestone` 0.6.7.6 仍 64.0、后续版本仍列 PL019                             | 遗留+新增         | 文档                      |

### 二、参考级观察项（已归拢，2026-12-04）

> 本轮 12 条已按“直接修 / 条件豁免 / 永久豁免”归拢：修复项见 `x.progress.md` FIX014.24–.34，豁免项见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

1. **A013 P1-1 闭环完整**：logic 心跳、`ShowWindow`/探针恢复/退出升级的 `Minimized(false)`、纯函数测试三件齐全。
2. **天气重试链身份化扎实**：`WeatherRetryChain { city, stage, epoch }` + 发送前 hero 复核 + bus 当前城市 toast 过滤，A013 P2-8 主路径封住。
3. **退出/关闭自愈结构清晰**：`CmdQueue` 满载待发、SaveNow 回执/300ms 超时、Close 1s/2s/3s 升级、`CancelClose` 先行（但 P2-4 回执身份需补）。
4. **toast 严格逐行文字盒落地**：`LayoutJob` 只取行文本，逐行 meta CJK 11.5 盒底对齐；10/10/12 内边距、5/3 间距、无关闭键、5s TTL 与 PATCH002.24 一致。
5. **文字盒/字体表与 core 分层纪律保持**：默认盒底不读 bbox；`text_ink`/`text_metrics` 公式与测试在位；core 依赖树零 egui/eframe。
6. **配置对账总体良好**：base.json 键有生产读取；README 徽章、base version、Cargo 前三段锚定在 0.6.7.7/0.6.7；UI_SHOT 自动 no-save、探针 env 严格 `== "1"`。

## 附录 A015：全量代码审计报告（第 15 轮，2026-12-04）

> 范围：`rs/crates/accel-core/src`、`rs/crates/accel-app/src` 全部源文件，`rs/config/static/*.json`，Cargo/build/CI，根文档与 UI 文档；排除 `rs/target/`、`.archived/`、`.temp/`、第三方依赖。
> 基线：HEAD `e81c1e3`（V0.6.7.8）；上轮 A014 基线 `11d9be0`。
> 方式：core 基础、core 业务、app 基础/控件、页面/配置/文档四路并行全文通读；主会话做 A014 回归复核、P2 亲核与跨组去重。只读审计，未修改任何代码。
> 机器验证：`cargo test --workspace` 276 通过（app 124 + bin 1 + core 151）；clippy 零警告；`pwsh rs/ci.ps1` ALL_GREEN。审计并发负载下曾出现一例测试超时，独立重跑与最终 ci 均通过，列入测试卫生 P3。
> 状态：✅ 收口（FIX015：32 项完成、8 项条件豁免、0 项待办；A015 观察项已归拢）。

### 零、上轮修复复核清单（A014）

| 上轮条目                | 现状          | 证据                                                                                                         |
| ----------------------- | ------------- | ------------------------------------------------------------------------------------------------------------ |
| P2-1 固定三位天数槽     | ⏸ 永久豁免    | 用户定案不承认 4 位天数，代码未改                                                                            |
| P2-2 toast 长串断行     | ✅ 闭环       | `toast.rs:113-136` `break_anywhere` + 5 行上限                                                               |
| P2-3 非 Windows 桩      | ◐ 部分        | `platform/mod.rs:64` 已补 `has_quit`；`shortcut_specs`/`parse_binding` 仍缺（P3-22）                         |
| P2-4 SaveNow 身份       | ✅ 主逻辑闭环 | `window.rs:532-539,797-800`、`bus.rs:270-278`；`ok=false` 仍计回执（P3-13）                                  |
| P2-5 配置写并发         | ✅ 闭环       | 调度改发 `SaveNow{0}`，写归主循环 `interface.rs:1126-1134`                                                   |
| P2-6 9999/超大 duration | ⏸ 永久豁免    | `alarm.rs:209-218`、`interface.rs:304-320` 未改                                                              |
| P2-7 世界库失败         | ◐ 部分        | `custom_cities` Option/busy_timeout/备份已做；`cached`、`store_candidates`、行级解码仍吞错（P2-2）           |
| P3-1 toast 残余         | ✅ 闭环       | 窄窗对称、标题 hover、5 行上限                                                                               |
| P3-2 InkKind 配对       | ◐ 主体闭环    | `kind_for` 在位；天气英文名残留（P3-21）                                                                     |
| P3-3 世界长文本         | ⏸ 条件豁免    | 维持 2026-12-04 裁决                                                                                         |
| P3-4 天气 tooltip/step  | ✅ 闭环       | `weather.rs:217-220,312-384`、`settings.rs:69-75`                                                            |
| P3-5 倒计时 CTA         | ✅ 闭环       | `countdown.rs:251-257,415-418`                                                                               |
| P3-6 闹钟反馈           | ◐ 闹钟闭环    | 具体错误/草稿/中线在案；倒计时同根因未覆盖（P3-20）                                                          |
| P3-7 配置卫生           | ◐ 主体闭环    | 5s/readout/代理 pending 已收口；`secs_token` 无上限（观察）                                                  |
| P3-8 注释族             | ◐ 部分        | 多处仍在（P3-26）                                                                                            |
| P3-9 死代码             | ◐ 部分        | `data::timezones`、derive、12 图标、`on_accent_color` 仍在                                                   |
| P3-10 测试卫生          | ◐ 部分        | notify/FPS 已修；`%TEMP%`/真实托盘/日缓存仍写（P3-23）                                                       |
| P3-11 日志 guard        | ✅ 主路径闭环 | `logging.rs:13-17,114-121` + 退出调用；panic 路径观察                                                        |
| P3-12 每帧克隆          | ⏸ 条件豁免    | 维持用户裁决                                                                                                 |
| P3-13 生命周期          | ◐ 主体闭环    | retry abort/hero 复核/AtomicI32/Clock 已做；geocode TTL 离线回归（P3-6）、Clock 未覆盖 AddAlarm/save（P3-2） |
| P3-14 主题/控件         | ◐ 部分        | 锁/滑块/text_fit 已修；键盘 pending、颜色静默、性能仍在                                                      |
| P3-15 文档口径          | ◐ 部分        | 版本链已同步；u 文档基线/尺寸/pin/昼夜图标仍漂移                                                             |

### 一、P0–P3 修复清单

**P0：无。P1：无。P2：3 条。P3：31 组。**

#### P2

| #    | 文件:行号                                                    | 类型   | 描述                                                                                                                                                                                                                    | 建议                                                                                      | 性质 | 影响面                        |
| ---- | ------------------------------------------------------------ | ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- | ---- | ----------------------------- |
| P2-1 | `alarm.rs:271-293`；`interface.rs:669,975-999`               | 1/2    | 重复闹钟无“创建/启用后当分钟不响”守卫：`should_trigger_on` 只判 HH:MM+星期，add/replace/toggle 不预置 `last_triggered`；在闹钟分钟点启用/编辑重复日，下一轮 tick 立即响。一次性路径有 `scheduled_at` 顺延，重复路径没有 | add/replace/toggle-on 用注入 now 预置当前分钟去重键；补“当分钟启用不响、下周同分钟响”测试 | 遗留 | 闹钟误响                      |
| P2-2 | `world_search.rs:346-370,389-424,450-456,461-468,500-503`    | 2/8/13 | A014 P2-7 残余：`cached` 全 `.ok()?` 静默；`store_candidates` 逐条 `let _ = execute` 吞错；`custom_cities` 行级 `filter_map` 可把全坏行变成 `Some(空)`，bus 会用空集合覆盖旧快照；`custom_by_name`/`remove_custom` 静默 | 读路径返 `Result`/失败日志；写路径收集首错；行级失败返 `None`；补锁库/坏行测试            | 遗留 | 世界城市缓存/自定义城市一致性 |
| P2-3 | `.github/workflows/rs-ci.yml:42,45,50`；`rs/ci.ps1:12,16,20` | 12/6   | 本地 `ci.ps1` 已加 `--locked`，workflow 三条 cargo 命令仍无；文件头“同一命令集”承诺失效，锁文件过期时 CI 可自行解析依赖并通过                                                                                           | workflow 补 `--locked`，与本地同源                                                        | 新增 | CI/构建复现性                 |

#### P3

##### 核心/闹钟/时间

| #    | 文件:行号                                                                                                          | 类型 | 描述                                                                                                                                              | 建议                                                          | 性质 |
| ---- | ------------------------------------------------------------------------------------------------------------------ | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- | ---- |
| P3-1 | `interface.rs:269-293,1016-1024`                                                                                   | 2/13 | `take_missed_alarms` 的 `settings::save` 失败只 warn，不发 `ConfigSaved(false)`；一次性卡已删、`last_run_at` 未落盘，重启会重复补提醒且用户无反馈 | 返回保存结果或发失败事件；补只读路径测试                      | 遗留 |
| P3-2 | `interface.rs:952-954,249-254,1384-1390`；`alarm.rs:126-140`                                                       | 10/1 | Clock 注入未贯穿 AddAlarm 与 save：`from_draft` 取真实钟，`save_config_now` 的 `last_run_at` 取 `iso_now()`；虚拟时钟无法确定性覆盖一次性排期     | `from_draft` 接 now；`save_config_now` 接 now；补虚拟时钟测试 | 遗留 |
| P3-3 | `interface.rs:129-131,1351-1353,322-325`                                                                           | 5/6  | 静态配置域空标题；说明区协议叙述停在 v1.3（types 已 v1.7）；`get_quick_alarm_target` 仅测试调用                                                   | 删空标题；补协议变更或指向 types；删/标注 API                 | 遗留 |
| P3-4 | `settings.rs:271-283`                                                                                              | 2/11 | `normalize_world_pins` 经 `world_search::by_name` 依赖 `CITIES` OnceLock；`settings::load` 早于 WorldSearch 初始化时 IANA 迁移静默跳过            | 注入 lookup 或显式初始化                                      | 遗留 |
| P3-5 | `data/timezones.rs:20-24,51`；`settings.rs:17-18,52-53`；`world_search.rs:117-119,127-129`；`time_dilation.rs:126` | 5/11 | `data::timezones` 零生产；`CountdownTarget`/`UserConfig` 的 `Deserialize` 未用；`all_names`/`tz_of`/`day_hours` 仅测试                            | 删除或登记保留理由 + 可失败锚定                               | 遗留 |

##### 天气/世界

| #     | 文件:行号                                             | 类型   | 描述                                                                                                                                       | 建议                                                            | 性质     |
| ----- | ----------------------------------------------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------- | -------- |
| P3-6  | `interface.rs:474,492-504`；`world_search.rs:341-358` | 1/2/13 | geocode TTL 过期后 `cached` 直接 None，interface 只在 Some 时做网络失败回退；过期缓存仍在库中却无法离线使用，30 天后断网搜表外城市直接报错 | 增加 ignore-TTL 的离线回退；补“过期缓存+网络失败仍回旧列表”测试 | 新增回归 |
| P3-7  | `world_search.rs:644-649`                             | 1      | `day_rel` 只处理 −1/0/+1，其余一律 Today；UTC−12 与 UTC+14 差 2 天时标签错误                                                               | 按日期差返回 Yesterday/Today/Tomorrow/None；补跨两日时区测试    | 遗留     |
| P3-8  | `world_search.rs:285-307,315-329`                     | 1/5    | `local_matches` 排序后仅 `dedup_by` 相邻同名；同 rank 不同来源可留重复；`migrate_custom_cities` 对内置同名只 add 不删                      | 按 name 全局去重；迁移时删除/忽略同名 custom                    | 遗留     |
| P3-9  | `world_search.rs:681-741`                             | 2/10   | `parse_geocode` 未校验空/非法 tz、空 name、非有限经纬度；候选可进缓存，点选后才被 `AddWorldCityEntry` 拒绝                                 | 解析层 `valid_timezone` + trim + finite；store 前统一过滤       | 遗留     |
| P3-10 | `world_search.rs:770-777`；`interface.rs:463-470`     | 9/2    | 搜索 query 无长度上限，直接分配并拼 URL；大段粘贴可造成长 SQLite 键/超长 URL                                                               | core/UI 双层 cap（如 64 字符）                                  | 遗留     |
| P3-11 | `pages/world.rs:633,786-793`                          | 13     | 搜索错误行 `text_fit` 后丢弃 `truncated`，无 hover 全文；长网络错误只能看到省略号                                                          | 保留截断标记并 hover 全文，或改分类短句                         | 遗留     |
| P3-12 | `window.rs:354-359`；`bus.rs:393-409`                 | 1/2/8  | `send_weather_refresh` 先插 `weather_loading`，`CmdQueue` 满/关闭时只记日志丢弃命令；无事件清 loading，天气页永久加载态                    | `send` 返回是否入队；失败移除 loading 或加超时                  | 新增     |

##### UI/控件

| #     | 文件:行号                                                                      | 类型    | 描述                                                                                                                                                        | 建议                                                                 | 性质               |
| ----- | ------------------------------------------------------------------------------ | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ------------------ |
| P3-13 | `bus.rs:270-278`；`window.rs:542-545`                                          | 1/13    | `SaveNowDone { ok:false }` 仍写 `save_now_done`，退出把它当有效回执立即放行；磁盘/权限失败只留 warn，无 toast                                               | 仅 `ok==true` 计回执；失败记录并提示/超时兜底                        | 新增               |
| P3-14 | `window.rs:514-524,783-790`                                                    | 1/2/13  | 几何保存优先 `inner_rect`，缺失时回退 `outer` 宽高；注释明确 outer 会逐次撑大。隐藏到托盘时 `inner_rect` 是否缺失需真机验证；`window_hidden` 未纳入保存门控 | `inner` 缺失跳过保存；`window_hidden` 纳入门控；补重启尺寸不增长测试 | 遗留（需验证）     |
| P3-15 | `rate_strip.rs:197-215`                                                        | 1/10    | 键盘方向键把提交时刻写入 memory，`on_commit` 等下次绘制才执行；400ms 内切页/进抽屉/退出会丢最后一次倍率持久化                                               | 待提交倍率入 `UiState`，退出/切页/抽屉关闭统一 flush                 | 遗留               |
| P3-16 | `text_fit.rs:5-34`                                                             | 1/2/9   | `0 < max_w < width("…")` 时仍 push 省略号，返回文本宽于盒；逐字符 `clone`+整串 layout 为 O(n²)                                                              | `ell_w >= max_w` 返回空串；改累计 advance                            | 新增               |
| P3-17 | `theme.rs:22-34`；`digits.rs:78-82`；`icons.rs:156-181`；`text_ink.rs:147-183` | 9       | 每帧 `format!` 颜色缓存键、每次 layout “0”、天气图标逐像素扫描图集；数据量小但属稳定分配/CPU                                                                | 缓存键改元组；数字/图标 bbox 按字号/ppp 缓存                         | 遗留+新增          |
| P3-18 | `theme.rs:22-34,37-60`                                                         | 2/11/13 | 颜色缺键/非法 hex 静默回退灰度，无 warn/构建期校验；写错色键只降低对比度，难定位                                                                            | 启动期统一校验并 warn 键名，或遍历全键测试                           | 遗留               |
| P3-19 | `layout_probe.rs:18-41`                                                        | 4/13    | `due`/`due_ink` 完全重复；两者锁 `.unwrap()`，探针线程 panic 后逐帧 panic，违背说明区“无 panic 面”                                                          | 抽公共节流；锁中毒恢复或返回 false                                   | 遗留               |
| P3-20 | `pages/countdown.rs:1146-1173`                                                 | 13/1    | 添加失败只显示固定“输入错误！”，空名时 `err_msg` 为空；成功发送即清草稿，后端同名/过期拒绝会丢输入                                                          | 错误行用具体 `err_msg`；草稿等 `ConfigSaved`/列表确认后再清          | 遗留               |
| P3-21 | `pages/weather.rs:350`                                                         | 11      | `en_ink` 用 `InkKind::Latin` 量 Barlow 英文名，按 FIX014.9 应为 `Digits`；盒高 12.5 vs 11.5，基线偏 0.5px                                                   | 改 `kind_for`/`Digits`，补盒型锚定                                   | 新增（修复不完整） |
| P3-22 | `platform/mod.rs:42-80`；`platform/hotkey.rs:21-45`                            | 11      | 非 Windows 桩仍缺 `shortcut_specs`/`parse_binding`，与“同接口零分叉”不符；CI 无跨平台 check                                                                 | 纯 token 读函数移出 cfg 或在桩补齐；补非 Windows check               | 遗留               |

##### 测试卫生

| #     | 文件:行号                                                                                                                                                                                                                                    | 类型 | 描述                                                                                                                                                       | 建议                                                                         | 性质 |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- | ---- |
| P3-23 | `settings.rs:328,564`；`file_io.rs:173,205,214-225`；`weather.rs:1270-1273`；`interface.rs:1441-1445`；`time_dilation.rs:92`；`world.rs:1091-1095`；`window.rs:1659-1693`；`logging.rs:230-246`；`tray.rs:170-178`；`audio.rs:72-75,130-133` | 10   | 测试仍写系统 `%TEMP%`、真实 exe WorldSearch、真实托盘；interface 测试写 `rs/target/.../lunar_day_cache.json`；audio 播放测试先开设备；world 页面测试不清理 | 统一项目 `.temp/` + RAII；注入 WorldSearch/TimeDilation；托盘/音频加环境门控 | 遗留 |
| P3-24 | `interface.rs:749-755,1126-1134,1317-1340`；`bus.rs` 测试                                                                                                                                                                                    | 10   | FIX014.4/.20 的 SaveNowDone、retry abort、hero 丢弃、P2-5 并发保存无 interface 级测试；bus 级 Toggle/CancelQuickAlarm 仍缺                                 | 补上述用例与并发保存锚定                                                     | 遗留 |

##### 死代码/注释/文档

| #     | 文件:行号                                                                                                                                                                                                                                                                                                                                                                                                                          | 类型 | 描述                                                                                                                                                                     | 建议                                        | 性质      |
| ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------- | --------- |
| P3-25 | `icons.rs:10-11,34-70,75-105`；`theme.rs:73-76`                                                                                                                                                                                                                                                                                                                                                                                    | 5    | 12 个 Icon 变体（Plus/Minus/Moon/Wind/Chevron*/Search/Droplet/Thermometer/Volume/VolumeOff）与 `on_accent_color` 零生产；`icons.rs:10` 仍称“自绘中国结”                  | 删除或注明保留理由 + 可失败锚定；订正注释   | 遗留      |
| P3-26 | `lib.rs:30-37`；`data/mod.rs:2,10-11`；`data/continents.rs:39-40`；`static_config.rs:148-149`；`chinese_calendar.rs:77,118,220-221,498-505`；`world_search.rs:1025-1033`；`audio.rs:107-108`；`clock.rs:1494`；`tools/alarm_text.rs:15-20`；`pages/mod.rs:61-62,321`；`weather.rs:825`；`tools/mod.rs:1-2`；`bus.rs:84-88,630-632`；`digits.rs:121-124`；`rate_strip.rs:364-370`；`notify.rs:46-60`；`font_profile.rs:121-132,145` | 6    | 说明区/注释漂移族：模块清单、消费方、协议 v1.3、241 城、已删 tools::clock、重复“输入”、digits「0」、rate_strip max<=min、notify 非 Windows 日志、font_profile 5 档写成 6 | 按现树逐处订正，`rg` 对账                   | 遗留+新增 |
| P3-27 | `README.md:34,84`；`w.study.md:166`；`u.UI_GLOSSARY.md:201,469`；`u.UI_MAP.html:2538,2713,2778`                                                                                                                                                                                                                                                                                                                                    | 6    | 文档称“hover 城市行才出现 pin”，代码 `world.rs:522-558` 每行无条件绘制 Pin                                                                                               | 统一改“pin 常显”，或改代码回 hover          | 遗留      |
| P3-28 | `u.UI_GLOSSARY.md:3,18,57,279,489`；`u.UI_MAP.html:6,1923-1924,3537,3637,4538`                                                                                                                                                                                                                                                                                                                                                     | 6    | u 文档基线/徽章/版本示例仍 0.6.7.7；A1 标题仍“天宫时计 · ACCELWORLD Clock”，实际 `V{version}`                                                                            | 基线改 0.6.7.8；A1 改读 `Static::version()` | 新增      |
| P3-29 | `u.UI_GLOSSARY.md:236,399,402`；`u.UI_MAP.html:4166,4237`；`w.study.md:123,147`                                                                                                                                                                                                                                                                                                                                                    | 6    | 世界行 59.5 vs 实际 60.0；天气指标 29.0 vs 28.0；u map“hero 72”无此 token；目标卡 56.0 vs 50.0；周块图标“=行高”vs token 12；G21 日期“盒内左对齐”vs 槽内居中              | 按代码现值改表                              | 遗留+新增 |
| P3-30 | `u.UI_GLOSSARY.md:203`；`u.UI_MAP.html:2746-2747`                                                                                                                                                                                                                                                                                                                                                                                  | 6    | 两文档写世界城市行有 14px 昼夜 Sun/Moon 图标，实际 `draw_city_row` 不画；core `is_day` 未接 UI                                                                           | 删除该行或接线并补宽度门控                  | 遗留      |
| P3-31 | `x.progress.md:56,1216`；`z.plan.md:4269-4270`                                                                                                                                                                                                                                                                                                                                                                                     | 6    | FIX014 组头写 31/31，逐条 `[x]` 实际 30 条（另有 .1/.6 永久、.10/.19 条件，共 34 编号）；A014 裁决把每帧克隆写成 P3-19（应为 P3-12）                                     | 组头改 30/30 并注明豁免口径；P3-19 改 P3-12 | 新增      |

### 二、参考级观察项（已归拢，2026-12-04）

> A015 的 27 条已按“简单修理 / 条件豁免 / 永久豁免”归拢：修复见 `x.progress.md` FIX015.36–.39，豁免见本文「审计观察项豁免定案清单」；2 条并入现有条件（A014-1、FIX015.15），toast Area ID 已在 A012-6 永久表。原文表格删除，避免文档内重复。

### 三、亮点

1. **上轮核心 P2 主路径闭环**：toast 长串、SaveNow 身份、配置写串行化、世界库损坏备份与 `custom_cities` Option 回推均在位。
2. **退出/保存结构清晰**：SaveNow 非 0 请求 ID、几何 `ConfigSaved` 不再冒充、300ms 超时兜底、Close 1s/2s/3s 升级。
3. **天气链路身份化扎实**：重试链 epoch、发送前 hero 复核、Quit abort、geocode TTL；双通道并发与 5/15/30/60/120s 阶梯保留。
4. **机器验证全绿**：276 测试、clippy 零警告、`ci.ps1` 四关卡 ALL_GREEN；core 依赖树零 egui/eframe。
5. **文档版本主链一致**：README 徽章、base.json、m.milestone、x.progress、z.plan 均为 0.6.7.8。

## 附录 A016：全量代码审计报告（第 16 轮，2026-12-04）

> 范围：`rs/crates/accel-core/src`、`rs/crates/accel-app/src` 全部源文件，`rs/config/static/*.json`，Cargo/build/CI，根文档与 UI 文档；排除 `rs/target/`、`.archived/`、`.temp/`、第三方依赖。
> 基线：HEAD `cb89195`（V0.6.7.9）；上轮 A015 基线 `e81c1e3`（V0.6.7.8）。
> 方式：五组并行只读通读（core 基础 / interface+alarm+audio / weather+world / app 基础设施 / pages+widgets），其中两组补跑；主会话做 A015 回归、跨组去重与 P2 亲核。只读审计，未修改业务代码。
> 机器验证：`pwsh rs/ci.ps1` ALL_GREEN；305 测试（app 134 + bin 1 + core 170）。
> 状态：✅ 收口（FIX016：24 项修复 + 11 项条件豁免 + 1 项撤回；ci ALL_GREEN，305 测试，UI_SHOT 六页 ok）。

### 零、上轮修复复核清单（A015）

| 上轮条目                                                                                                    | 现状                  | 证据                                                                                                                                                                                                                                               |
| ----------------------------------------------------------------------------------------------------------- | --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P2-1/P2-2/P2-3                                                                                              | ✅ 仍在               | `alarm.rs:296-306,467-483,501-530` 当分钟守卫；`world_search.rs:357-408,442-489,512-525` 错误日志与主写首错；`.github/workflows/rs-ci.yml:42,45,50` 与 `ci.ps1:12,16,20` 的 `--locked`                                                             |
| P3-1/P3-3/P3-5/P3-6/P3-8/P3-9/P3-10/P3-11/P3-13/P3-18/P3-19/P3-20/P3-21/P3-23/P3-25/P3-27/P3-29/P3-30/P3-31 | ✅ 闭环               | 补提醒 bool 回执、协议 v1.7、timezones 仅测试、geocode stale 回退、同名去重、输入校验、query 上限、错误 hover、SaveNow 回执、颜色校验、probe 锁、倒计时错误、天气英文名 Digits、测试沙箱、图标收敛、pin 文档、尺寸/令牌、昼夜图标退役、FIX014 计数 |
| P3-2/P3-4/P3-7/P3-12/P3-15/P3-17/P3-22/P3-24                                                                | ⏸ 条件豁免维持        | Clock 注入、pin 迁移顺序、`day_rel` ±1、天气 loading、键盘 pending、每帧分配、非 Windows 桩、interface/bus 集成测试；8 项条件不变                                                                                                                  |
| P3-16/P3-23/P3-26/P3-28/P3-29                                                                               | ◐ 部分                | `text_fit` O(n²) 仍在；测试 `.temp` 清理不完整；注释漂移残留；u 文档仍 0.6.7.8；`w.study.md:147` 目标卡 56.0 实际 50.0                                                                                                                             |
| P3-14                                                                                                       | ✅ 代码闭环，真机待验 | `window.rs:514-533,786-800` 隐藏/缺 inner 跳过保存；托盘退出重启尺寸待真机确认                                                                                                                                                                     |

> A015 共 34 条：**21 条闭环、8 条条件豁免、5 条部分**，未发现回退。
> 修正：A015 FIX015.32 的“目标卡 56.0 正确”结论撤销——`target_row_height` 使用 `digit_font(meta)` + `Digits` 日期盒 9.5，实际 **50.0**；`u.UI_GLOSSARY.md:177,394` 与 `u.UI_MAP.html:2477,4154` 的 50.0 正确，`w.study.md:147` 已由 FIX016.08 订正为 50.0。
> A015 观察项 27 条已归拢，原文表删除；8 项条件豁免沿用原表，本轮不新增豁免。

### 一、P0–P3 修复清单

**P0：无。P1：无。P2：5 条（另 1 条撤回：既定策略）。P3：24 组。**

#### P2

| #            | 文件:行号                                                                 | 类型    | 描述                                                                                                                                                                                                 | 建议                                                                                                                  | 性质       | 影响面            |
| ------------ | ------------------------------------------------------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | ---------- | ----------------- |
| P2-1（撤回） | `pages/clock.rs:1420-1423,1429-1436`                                      | 1/6/11  | 原报告误判：盘下读数「现实」值的偏移是既定策略，不是缺陷；用户已明确撤回                                                                                                                             | 不改代码；从 FIX016 撤回，记录为既定策略                                                                              | 撤回       | GUI 面板          |
| P2-2         | `pages/countdown.rs:111-115`；`interface.rs:563`                          | 1/10/11 | 倒计时目标列表未按 `at` 排序；接口注释明确“按 at 升序由页面层排序”。截图顺序 342/392/86/1123/88 天                                                                                                   | `targets.sort_by_key` 按 `at` 排序；列表脉冲按目标名/key，不按最后一行；补乱序测试                                    | 遗留       | GUI 面板          |
| P2-3         | `pages/countdown.rs:1101-1105,1181-1197`                                  | 1/2/13  | 格式错误文案约 70+ 字符，12px 下超过抽屉内容宽 310；右对齐无 `text_fit`/换行，左半段被裁并覆盖「目标名称/目标时刻」标签                                                                              | 短句 + `text_fit` + hover 全文，或单独一行重算页脚；补非法格式截图锚定                                                | 修复不完整 | GUI 面板          |
| P2-4         | `world_search.rs:168-183,236-241,276-283,658-684`                         | 2/8/13  | 城市主表自愈链不完整：单行类型损坏 → `load_cities` 全量 Err → `CITIES` 不 set；`sync_seed_table` 只比行数；`ALTER` 全 `let _ =` 后无条件 bump `user_version`。世界列表为空、天气“未知城市”，不能自愈 | 解码失败备份并重建 `city` 表（保留 custom/geo）；`ALTER` 只吞 duplicate-column，bump 前校验列；补坏行/缺列测试        | 遗留       | 世界城市/天气服务 |
| P2-5         | `interface.rs:258,1042-1053`；`window.rs:116-125`；`interface.rs:707-712` | 1/8/13  | `save_config_now` 无条件推进 `last_run_at`，而启动补提醒延迟 5s；窗口内任何保存（当分钟闹钟 SaveNow、ApplyRate、几何、退出）都会覆盖基线，`take_missed_alarms` 返回空，错过闹钟不补                  | 构造期快照 `startup_last_run_at`，补提醒只读快照；或保存不推进 `last_run_at`；补“当分钟闹钟 + 前序错过 + 5s 延迟”测试 | 遗留       | 闹钟服务          |
| P2-6         | `interface.rs:740-747,1174-1186`                                          | 1/9     | 每轮比较 `tick_interval_ms`，一变就 `tick_sleep.reset(now+period)`。拖拽倍率 11–60× 时每帧 SetRate 把 tick 推后整周期，连续拖动期间 Tick 不到，时钟读数冻结                                          | 维护绝对 `next_tick_at`，period 变化只按旧截止重算；或 `interval` + `MissedTickBehavior::Skip`；补持续改 rate 测试    | 遗留       | 主流程编排        |

#### P3

| #     | 文件:行号                                                                                                                                                                                                                                                                                                               | 类型    | 描述                                                                                                                                                                                                                                                                                                     | 建议                                                                                                                 | 性质           | 影响面       |
| ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | -------------- | ------------ |
| P3-1  | `interface.rs:508`；`settings.rs:82,314,322-323`；`window.rs:337,1235,1663,1784-1787`；`chinese_calendar.rs:409,412,414`；`data/mod.rs:2,11-13,15-17`；`time_dilation.rs:71`；`countdown_input.rs:92`；`world_cities.rs:23`；`lib.rs:37-38`；`world_search.rs:140,185-186,276,603,706-707,889-890,905,926,943,967,1244` | 6       | 注释/说明区漂移：241→291；`timezone`/“基准时区”退役；`>2026`→`>2027`；`y.problems#7`→`#8`；`data/mod` 漏 continents、把删除说明当数据源；`parity.rs` 已不在仓库；`DayCacheEntry` 8 项写成 5；`lib.rs` 依赖方向表述反；`world_search` 缺 `///` 与恢复/上限/geocode 失实描述                               | 一次注释批量订正；`rg` 对账                                                                                          | 遗留+新增      | 跨模块       |
| P3-2  | `u.UI_GLOSSARY.md:3,9,100,103,177,190,279,394,466,467,489`；`u.UI_MAP.html:6,1923-1924,2477,3425,3540,3640,4154,4491,4540`；`w.study.md:147`；`m.milestone.md:12,16`；`x.progress.md:1268`；`README.md:111`                                                                                                             | 6       | 文档对账：u 两件仍 0.6.7.8；B12 `draw_centered` 已删（现 `draw_bottom`）；B15 “短窗 30”实际 28/24；错误行仍写固定「输入错误！」；闹钟页脚“无错误行”实际有；countdown 0.5 收号已删；w.study 目标卡 56.0 实际 50.0；m.milestone 27 项/u 文档 0.6.7.9 失实；x.progress 漏 2 条并入；README timezones 仅测试 | 一次文档提交；`rg` 对账 0.6.7.8 / 56.0 / draw_centered / 30px / 输入错误                                             | 新增+遗留      | 文档         |
| P3-3  | `world_search.rs:369-379`；`interface.rs:489-495`                                                                                                                                                                                                                                                                       | 13/10   | 正常 cache miss 的 `QueryReturnedNoRows` 被当故障 WARN；`cached` + `cached_any_age` 每个新 query 产生两条假 WARN                                                                                                                                                                                         | 与 `custom_by_name:544` 同口径，no-row 直接 None 不打日志                                                            | 新增回归       | 日志         |
| P3-4  | `world_search.rs:424-430,443-489,590-601`；`interface.rs:405`                                                                                                                                                                                                                                                           | 13/2    | 写失败语义不闭合：`store_candidates` 打开失败无日志；事务开启失败丢 `e`；`remove_custom` 返回 `()`，删除失败仍可能 `ConfigSaved(true)`，custom 残留                                                                                                                                                      | 补错误详情；`remove_custom` 返 bool 并聚合结果                                                                       | 遗留           | 世界城市缓存 |
| P3-5  | `weather.rs:859-872`；说明区 `994-996`                                                                                                                                                                                                                                                                                  | 1/13    | 3xx 未拦，落入 `json()`；读体超时/body 错误统一归 `Parse`（不可重试），说明区承诺“非 2xx/超时 → Network”                                                                                                                                                                                                 | 先判 `status().is_success()`；`json()` 错误按 `is_timeout/is_body`→Network、`is_decode`→Parse；补 302/发头后停住测试 | 遗留           | 天气服务     |
| P3-6  | `interface.rs:804-806,825-829,929-947`                                                                                                                                                                                                                                                                                  | 1/8     | 快速切城 A→B→A→B：B 旧请求在飞，新 B 被去抖跳过且不 `begin`；旧 B 失败时 epoch 非当前链，不再排阶梯重试                                                                                                                                                                                                  | 去抖命中时校验在飞任务链身份，不属于则 force 替换/补发；补延迟桩时序测试                                             | 遗留（需验证） | 天气服务     |
| P3-7  | `interface.rs:843-874,1263-1269`                                                                                                                                                                                                                                                                                        | 1/13    | `StaleServed` 无论 source 是 Network/Parse/Coords 都写“稍后自动重试”，Parse/Coords 实际不重试                                                                                                                                                                                                            | 按 source 分类文案                                                                                                   | 遗留           | 天气服务     |
| P3-8  | `interface.rs:1124-1136,568-601`                                                                                                                                                                                                                                                                                        | 11/13/2 | `AddCountdownTarget` 预检只判空名/精确同名；过去时刻/空白名/带空白同名通过预检，方法 false 仍发 `ConfigSaved(false)`，bus 弹“配置保存失败”且 pending 卡住                                                                                                                                                | 预检复用方法校验，或三态 `Ok/Rejected/IoFailed`                                                                      | 遗留           | GUI 面板     |
| P3-9  | `rate_strip.rs:6,197-210,359-362`；`weather.rs:30-32`；`world_search.rs:889-890`；`interface.rs:477-481`；`pages/world.rs:698-708`                                                                                                                                                                                      | 3/12    | 可调参数未 token 化：rate 键盘 400ms、weather 淡入 0.16s、`MAX_SEARCH_CHARS=64`；UI 输入框无 `char_limit`，注释写“core/UI 双层”                                                                                                                                                                          | 入 `motion.*`/`base.world_search_max_query_chars`，输入框消费                                                        | 新增           | 配置体系     |
| P3-10 | `world_cities.rs:7-14`；`world_search.rs:819-832,299-305`；seed `city` 表                                                                                                                                                                                                                                               | 1/10    | pinyin 单字默认读音多音字错误：重庆 `zhongqing/zq`、柏林 `bailin`；geocode/旧 custom 迁移写入错误 `name_en`                                                                                                                                                                                              | 词组级多音字别名（保留双读）并重生成 seed；补重庆/柏林测试                                                           | 遗留           | 世界城市搜索 |
| P3-11 | `world_search.rs:876-887,1164-1207`；`weather.rs:320-324,459-465,1272-1276`                                                                                                                                                                                                                                             | 10      | 关键规则缺测试：`passes_city_filter`、不同 rank 非相邻同名去重、store 复滤、`proxy_label` 脱敏、磁盘缓存年龄、weather 缓存 RAII                                                                                                                                                                          | 补纯函数/边界测试                                                                                                    | 遗留           | 测试         |
| P3-12 | `alarm.rs:537-555,296-306`                                                                                                                                                                                                                                                                                              | 1       | 一次性闹钟恰在计划分钟 00 秒重新启用：`scheduled_at() < now` 为 false 不刷新 `created_at`；`arm_guard` 写入当分钟键，本分钟跳过，之后计划日已过仍 enabled，永不触发                                                                                                                                      | 条件改 `<=` 或命中后刷新 `created_at`；补 VirtualClock 恰分钟用例                                                    | 新增           | 闹钟服务     |
| P3-13 | `theme.rs:3,200`；`ui.json:460,486`；`pages/world.rs:378-382,441,474,519`                                                                                                                                                                                                                                               | 2/6     | `text_meta` 在 hover_bg 上 4.42:1 < 4.5；世界城市行 hover 英文名/日标签/时区偏移均用 `ink.meta`                                                                                                                                                                                                          | 调 `hover_bg` 或 `text_meta`；hover 配对入对比度矩阵                                                                 | 新增           | GUI 面板     |
| P3-14 | `window.rs:612-616,798-801`；`y.problems.md:95`                                                                                                                                                                                                                                                                         | 6/13/10 | `ForceExit` 日志写“数据已保存”，但 `exit_ready` 允许 300ms 超时无回执放行，超时/落盘失败仍 `exit(0)`                                                                                                                                                                                                     | 日志改“回执未确认/超时放行”；脚本可辨时用独立退出码                                                                  | 新增           | 主流程编排   |
| P3-15 | `bus.rs:612-621`；`accel-core/src/audio.rs:72-96`；`notify.rs:35`                                                                                                                                                                                                                                                       | 2/13    | 自定义铃声 `play_file` 返回值被忽略；文件移动/删除/解码/设备失败无预设回退；toast `.sound(None)` 静音，可能完全无声                                                                                                                                                                                      | 失败时 `play_preset(default)` 并留日志                                                                               | 遗留           | 托盘与音频   |
| P3-16 | `window.rs:1366-1371,1390-1401`                                                                                                                                                                                                                                                                                         | 3/11/12 | `font_family` 允许非 MiSans 并走系统字体，但 `install_weight_families` 无条件注册 MiSans Medium/Semibold；换族后正文与标题不同源                                                                                                                                                                         | 仅 MiSans 分支注册字重族；非 MiSans 回退同族/按 token 加载                                                           | 新增（前瞻）   | GUI 面板     |
| P3-17 | `clock.rs:963-968`；`motion.rs:21-28`；`countdown.rs:285-294`；`world.rs:104-113`；`alarm.rs:136-150`                                                                                                                                                                                                                   | 6/11    | 减少动效未覆盖：金圈厚度直接 `animate_value_with_time`；`list_pulse` 不看 `reduce_motion`，三页仍 120ms 淡入                                                                                                                                                                                             | 金圈走 `motion::anim`；`list_pulse` 加 ctx，reduce 时返回 1.0                                                        | 新增           | GUI 面板     |
| P3-18 | `pages/countdown.rs:1061-1067,1167-1179`；`bus.rs:272-281`；`interface.rs:1124-1137`                                                                                                                                                                                                                                    | 1/2/13  | pending 门闩在后端拒绝/保存失败后阻止重试；列表不变，再点添加 no-op，只能改输入                                                                                                                                                                                                                          | `ConfigSaved(false)`/拒绝清 pending 并示错，或 1–2s 超时允许重发                                                     | 新增           | GUI 面板     |
| P3-19 | `pages/alarm.rs:885-975`；`primary_button.rs:15-78`；`world.rs:523-611`；`countdown.rs:983-1027`；`alarm.rs:337-371,726-773,789-852`                                                                                                                                                                                    | 11/6/10 | 键盘一致性：闹钟页脚无 Enter 提交；主按钮/pin/delete 有焦点环但只判 `clicked()`；重复圆钮/重置图标无焦点环                                                                                                                                                                                               | 抽 `clicked_or_keyboard`；闹钟页脚补 Enter/lost_focus；重复钮/重置补焦点环                                           | 新增           | GUI 面板     |
| P3-20 | `pages/world.rs:77-81,133-135`；`settings.rs:270-272`                                                                                                                                                                                                                                                                   | 1/2/6   | 无法解析的 world pin 静默隐藏且不可删除：settings 承诺保留待回显，页面 `filter_map` 丢弃；hero 落到该 pin 也不显示                                                                                                                                                                                       | 统一契约：装载期剔除+warn 或页面占位行（名称+删除）                                                                  | 遗留（需验证） | GUI 面板     |
| P3-21 | `pages/weather.rs:550-556`                                                                                                                                                                                                                                                                                              | 1/2     | 短数据时间轴 `[0,n/3,2n/3,n-1]` 在 n=2/3 重复标签，同一 x 二次绘制                                                                                                                                                                                                                                       | 排序去重，n<4 按实际点数分配；补 2/3/4 点测试                                                                        | 新增（防御）   | GUI 面板     |
| P3-22 | `pages/world.rs:1074-1081`；`interface.rs:1084-1093`                                                                                                                                                                                                                                                                    | 1/2/13  | 搜索候选点选即清弹层，后端空名/非法 tz 只 warn 不发事件；添加失败只有通用 toast，用户看不到城市也看不到原因                                                                                                                                                                                              | 预检同规则，或 core 增 `WorldCityAddFailed` 并保留弹层/行内错误                                                      | 遗留（需验证） | GUI 面板     |
| P3-23 | `widgets/text_fit.rs:27-36`                                                                                                                                                                                                                                                                                             | 9       | 逐字符 `out.clone()` + 整串 `layout_no_wrap`，O(n²) 且分配；多页每帧使用；A015 P3-16 只修极窄盒                                                                                                                                                                                                          | 累计 advance 或二分；可并入 FIX015.20 条件                                                                           | 遗留           | GUI 面板     |
| P3-24 | `world.rs:1097-1109`；`file_io.rs:172-179,205-228`；`time_dilation.rs:375-379`；`day_cache.rs:83-87`；`weather.rs:1272-1276`                                                                                                                                                                                            | 10      | 测试 `.temp` 清理不完整：world 每 pid 建库不删；file_io 留文件；time_dilation/day_cache 只删文件不删目录；weather 手工清理非 RAII                                                                                                                                                                        | 抽公共 RAII 沙箱或结束 `remove_dir_all`                                                                              | 遗留           | 测试         |

### 二、参考级观察项（已归拢，2026-12-04）

> A016 的 14 行观察项已按“去重 / 简单修理 / 永久 / 条件”归拢：5 条已在旧表覆盖不重复（CmdQueue→FIX015.15、PageHeader→A012、`entry_by_name`→A015 条件、非法代理→A015 永久、旧 retry task→A015 永久）；6 条简单修理见 `x.progress.md` FIX016.32–.37；7 条永久 + 5 条条件见本文「审计观察项豁免定案清单」。原文表格删除，避免文档内重复。

### 三、亮点

1. **五组通读闭环**：core 基础、interface+alarm+audio、weather+world、app 基础设施、pages+widgets 全部覆盖；两组补跑后交叉复核。
2. **A015 修复留存良好**：当分钟闹钟守卫、世界库错误日志、SaveNow 身份、颜色校验、probe 锁、测试沙箱均在位；未发现回退。
3. **机器验证全绿**：290 测试（app 128 + bin 1 + core 161）、clippy `-D warnings`、`ci.ps1` 四关卡 ALL_GREEN。
4. **错误处理继续收敛**：天气 stale 回退、geocode 校验、世界库备份、托盘/音频降级路径完整。
5. **文档与代码对账意识建立**：本轮把 A015 遗留的 241/0.6.7.8/56.0 等漂移全部定位，进入 FIX016 收口。

## 附录 A017：全量代码审计报告（第 17 轮，2026-12-05）

> 范围：`rs/crates/accel-core/src`、`rs/crates/accel-app/src` 全部源文件，`rs/config/static/*.json`，`rs/data/*.json`，Cargo/build/CI，根文档与 UI 文档；排除 `rs/target/`、`.archived/`、`.temp/`、`.agents/`、第三方依赖。
> 基线：HEAD `46a3fc9`（V0.6.7.10）；上轮 A016 基线 `cb89195`（V0.6.7.9）。
> 方式：七组并行只读通读（core 基础 / interface+alarm+audio / weather+world / app 基础设施 / pages / widgets / 配置构建文档）+ 主会话 A016 回归复核、P2 亲核与跨组去重。
> 机器验证：`pwsh rs/ci.ps1` ALL_GREEN；305 测试（app 134 + bin 1 + core 170）。
> 状态：✅ 收口（FIX017：14 项修复 + 9 项条件豁免；ci ALL_GREEN，312 测试，UI_SHOT 六页 ok）。
> 定案（2026-12-05）：FIX017.02/.04/.05/.06/.09/.11/.15/.18/.20 条件豁免，触发条件见「审计观察项豁免定案清单」条件表；其余 11 项修复 + 2 项观察项修复 + 收尾已完成。

### 零、上轮修复复核清单（A016）

| 上轮条目                                                   | 现状                                             | 证据                                                                                                   |
| ---------------------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------ |
| P2-1                                                       | 撤回，未改代码                                   | 盘下读数偏移按既定策略保留                                                                             |
| P2-2 / .3 / .4 / .6                                        | ✅ 主路径在位；P2-4 旧库补列有缺口（P3-1）       | `countdown.rs:1061`、`text_fit` 错误行、`world_search.rs:182/306/757`、`interface.rs:746-751`          |
| P2-5                                                       | ⏸ 条件豁免维持                                   | `save_config_now` 仍无条件推 `last_run_at`                                                             |
| P3-1 / .2 / .3 / .4 / .7 / .8 / .9 / .11 / .17 / .23       | ✅ 主路径在位                                    | 注释族、文档、cache miss、写删语义、stale 文案、倒计时预检、token、测试锚定、减少动效、text_fit 线性化 |
| P3-5                                                       | ✅ 响应分类在位；⚠ 非 2xx 日志回归               | `weather.rs:858` 判 2xx；`857-861` 无条件 WARN（P3-2）                                                 |
| P3-14                                                      | ✅ ForceExit 分档日志在位；⚠ 文档/普通超时未收全 | `window.rs:612-620`；`y.problems.md:95` 仍称数据安全（P3-9）                                           |
| P3-19                                                      | ✅ 键盘激活行为在位；⚠ helper 消费分支不可达     | `interaction.rs:12-25`；egui 0.37 fake-click 先命中（P3-12）                                           |
| P3-24                                                      | ◐ 主体 RAII 在位；残余测试未收口                 | `time_dilation.rs:349,362`、`logging.rs`、`interface.rs:2446`（P3-15）                                 |
| P3-6 / .10 / .12 / .13 / .15 / .16 / .18 / .20 / .21 / .22 | ⏸ 10 项条件豁免维持                              | 未发现触发条件的新证据                                                                                 |
| 结论                                                       | 无功能回退；4 处收口不完整 + 1 处日志回归        | 详见 P3-1/.2/.9/.12/.15                                                                                |

### 一、P0–P3 修复清单

**P0：无。P1：无。P2：1 条。P3：19 组。**

#### P2

| #    | 文件:行号                                                                          | 类型   | 描述                                                                                                                                                                                                                                   | 建议                                                                                                                         | 性质 | 影响面   |
| ---- | ---------------------------------------------------------------------------------- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- | ---- | -------- |
| P2-1 | `pages/countdown.rs:1093-1118`（计算）；`:1122-1139`（绘制）；`:1179-1191`（发送） | 1/2/13 | 页脚在绘制名称/时刻输入框**之前**计算 `err_msg` 与 `local_at`。同帧内 TextEdit 经键入/粘贴/IME commit 更新后点击“添加”，发送的仍是旧时刻；名称取当前值，名称与时刻可能不匹配；旧值合法而新值非法时会静默发送。IME 回车提交是可达路径。 | 把 `(err_msg, local_at)` 计算移到字段绘制与 `edited` 处理之后，或在 `do_add` 分支内用当前草稿重算；补“同帧编辑 + 提交”测试。 | 新增 | GUI 面板 |

#### P3

| #     | 文件:行号                                                                                                                                                                                                                                          | 类型    | 描述                                                                                                                                                                                                                                                                                                                                   | 建议                                                                                                                        | 性质                             | 影响面        |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | -------------------------------- | ------------- |
| P3-1  | `world_search.rs:663-667,292-301,756-772,1255-1266`                                                                                                                                                                                                | 2/13/10 | `open()` 对 `user_version>=1` 直接返回，旧版本 `ALTER` 失败留下的缺列库永不补列；`rebuild_city_table` 的 `INSERT INTO city SELECT *` 在 `city` 缺列时列数不符，自愈失败。自定义城市/geocode 缓存可长期不可用。                                                                                                                         | `version>=1` 也跑 `pragma_table_info` 校验；`city` 缺列用显式列清单或重建表；补旧库缺列样本测试。                           | 遗留（A016 P2-4 未收口）         | 世界城市/天气 |
| P3-2  | `weather.rs:857-861`                                                                                                                                                                                                                               | 10/13   | 非 2xx 分支忽略 `warn` 参数，改回无条件 `tracing::warn!`。有代理时落败侧 4xx/5xx、另一侧成功，每次拉取仍留假失败 WARN。                                                                                                                                                                                                                | 改回 `log_channel_failure(warn, …)`；补“代理 500 + 直连 200”日志级用例。                                                    | 回归（FIX016.11）                | 天气/日志     |
| P3-3  | `weather.rs:879-887,916-917`；`interface.rs:515-516`                                                                                                                                                                                               | 1/11/13 | 有代理时 `fetch_json_with_fallback` 每侧只发一次，`fetch_json_url` 的唯一调用方 geocode 搜索没有天气的外层阶梯；无代理时反而有内层重试。开代理后世界搜索更脆弱。                                                                                                                                                                       | 为 geocode 加独立小重试，或接入统一重试阶梯；至少补注释与产品定案。                                                         | 新增                             | 世界搜索      |
| P3-4  | `world_search.rs:982-991`；`interface.rs:480-483`                                                                                                                                                                                                  | 1/2     | FIX016.34 的判空只覆盖空白与 `'`/`-`/`.`/`’`；全角逗号/句号/问号、emoji 等仍会进入 geocode 并发网络请求。                                                                                                                                                                                                                              | 归一化后追加“无字母/数字/汉字/拼音字符即空”判定，或扩充剥离集合；补全角标点/emoji 用例。                                    | 新增（FIX016.34 覆盖不全）       | 世界搜索      |
| P3-5  | `toast.rs:126-135`                                                                                                                                                                                                                                 | 1/3/6   | 正文超过 5 行时 `lines.truncate(5)`，再对第 5 行 `text_fit`；该行是 wrap 行，宽度必然 ≤ 内容宽，`fit` 原样返回并忽略 `truncated`，用户看到 5 行完整文本却不知道后面还有内容。5 行上限亦未 token 化。                                                                                                                                   | 截断时显式补 `…`（预留省略号宽或 fit 后强制追加）；`toast_max_lines` 入 token；补 >5 行用例。                               | 遗留（FIX014.8 语义未落地）      | GUI 面板      |
| P3-6  | `alarm.rs:126-140,472-479,516-523`；`pages/alarm.rs:878-893`                                                                                                                                                                                       | 1/2/4   | 闹钟“同时间同标签”判重用原始字符串：`"起床"` 与 `"起床 "`、旧档 `"09:00:00"` 与新建 `"09:00"` 可绕过，生成同分钟重复闹钟（双铃声/双通知）。                                                                                                                                                                                            | core 统一 `trim` label 与 `HH:MM` 规范化，暴露 `duplicate_key(time,label)` 供 UI 复用；装载/草稿/替换三路径同源。           | 遗留                             | 闹钟服务/GUI  |
| P3-7  | `pages/alarm.rs:995-1018`                                                                                                                                                                                                                          | 2/6/13  | 闹钟页脚错误文案按整个 footer 宽 `text_fit`，再右对齐画在标签行顶端；310 内容宽下最长格式错误约 199px，会覆盖“时间”标签；`truncated` 被丢弃，无 hover 全文。                                                                                                                                                                           | 复用倒计时口径：按“时间标签右侧剩余宽”限宽，截断时 hover 全文；或改独立错误行。                                             | 新增（与 FIX016.03 不一致）      | GUI 面板      |
| P3-8  | `pages/alarm.rs:855-872`；`interface.rs:1005-1016`；`alarm.rs:501-533`                                                                                                                                                                             | 1/8/11  | 重复圆钮每次基于当前 `alarm` 快照克隆整卡发 `ReplaceAlarm`。若开关/另一重复按钮的命令尚未回推 `AlarmsChanged`，第二次点击会用旧快照覆盖第一次修改，连续快速编辑可丢修改。                                                                                                                                                              | 增加按 id 的 `SetAlarmRepeatDays`/`ToggleRepeatDay` 窄命令，或后端按 id 只合并 `repeat_days`；页面不要用旧整卡覆盖。        | 遗留（条件触发）                 | 闹钟服务/GUI  |
| P3-9  | `window.rs:544-549,581,842`；`y.problems.md:95`                                                                                                                                                                                                    | 6/10/13 | FIX016.20 只给 ForceExit 加了“已确认/未确认”日志；普通 300ms 超时无回执放行仍无日志，函数注释与 `y.problems` 仍称“SaveNow 回执已到，数据安全”。                                                                                                                                                                                        | 超时且 `ack=false` 时补 warn（带 request_id）；同步 `window.rs:581/842` 与 `y.problems.md:95`。                             | 遗留（A016 P3-14 未收全）        | 主流程/文档   |
| P3-10 | `bus.rs:395-413`                                                                                                                                                                                                                                   | 8/11    | `CmdQueue::push` 先 `try_send`；当 `pending` 非空且通道恰好有空位时，新命令直发越过已排队旧命令。跨帧退出路径被 `drain` 先 flush 挡住，实际影响限于同帧批命令/几何；条件触发。                                                                                                                                                         | `pending` 非空时一律入队，或先 flush 再直发；保持严格 FIFO；补“排队 SaveNow + 后发命令”测试。                               | 遗留（FIX015.15 条件域，未触发） | 主流程/配置   |
| P3-11 | `interface.rs:740-742,1396,1404-1406`；`static_config.rs:148-150`；`chinese_calendar.rs:117-118`；`data/continents.rs:38-40`；`widgets/mod.rs:2-4,29-32`；`text_fit.rs:1`；`interaction.rs:34`；`world_search.rs:417,1431`；`weather_codes.rs:121` | 6       | 源码注释/说明区漂移族：Tick 仍写“倍率变化 reset 重排”；Static 消费方漏 app 多模块；2027 导出提示已过期（数据已覆盖 2027，下一维护点 2028）；大陆说明写“美洲不细分南北”而表返回北/南美洲；widgets 清单漏 `interaction`；`text_fit` 仍写“逐字符试排”；interaction 消费方写成 `primary_button`；world/weather_codes 行号与 API 描述过期。 | 一次注释批量订正；`rg` 对账；与 FIX016 的注释族合并收口。                                                                   | 遗留+回归（A016 漏改）           | 文档/跨模块   |
| P3-12 | `interaction.rs:12-25`；`dock.rs:93-94,148-149`；`switch.rs:80-82`；`page_header.rs:96-98`；`pages/alarm.rs:501-503`                                                                                                                               | 4/5/11  | egui 0.37 对聚焦的 `Sense::click` 控件在 Enter/Space 置 `FAKE_PRIMARY_CLICKED`，`resp.clicked()` 已为 true；helper 的 `consume_key` 分支实际不可达，注释承诺的“避免同帧滚动”未实现；dock/switch/page_header/快捷胶囊仍各自手写 `key_pressed`。                                                                                         | 若只依赖 fake-click：删除 helper 手动 consume 分支并统一四处；若需同帧去重：在 `clicked()` 前显式 `consume_key`；同步注释。 | 新增（A016 P3-19 不完整）        | GUI 面板      |
| P3-13 | `pages/clock.rs:1121-1126`                                                                                                                                                                                                                         | 3/12    | AM/PM 胶囊半日切换 `160.0` 直接写在页面，未走 `motion_ms` token；与 A016 P3-9 已 token 化的 weather/rate 同类。                                                                                                                                                                                                                        | 增 `motion.half_pill_ms`（或复用统一动效 token）并消费；补 token 断言。                                                     | 遗留（A016 P3-9 同类）           | GUI/配置体系  |
| P3-14 | `window.rs:1174-1185`；`rs/README.md:19`                                                                                                                                                                                                           | 10/6    | UI_SHOT 未给 geometry 时默认 1200×720；首帧按显示器工作区夹取，超过时直接回落最小 560×420（如 1920×1080@150% 工作区约 1280×680）。README 示例未传 geometry，截图矩阵可能不是 1200×720。                                                                                                                                                | 默认几何按工作区计算，或 UI_SHOT 模式跳过 clamp 并打印实际 inner size；补小屏/高 DPI 用例；README 示例补 geometry。         | 遗留（条件触发）                 | 测试          |
| P3-15 | `time_dilation.rs:349,362`；`logging.rs:230-241,248-268`；`interface.rs:2446-2468`；`weather.rs:1386-1392`；`world_search.rs:1142-1155`；`interface.rs` CheckMissedAlarms 失败分支                                                                 | 10      | 测试隔离/锚定缺口：两个 time_dilation 用例仍写 `target/debug/deps/config` 日缓存；logging/interface 测试仍手工删目录；`disk_cache_age_boundary` 用当前秒写 `fetched_at=max`，跨秒偶发失败；同名去重测试两候选相邻且同 rank；“发头后停住/body 超时”未测；`CheckMissedAlarms` 保存失败分支无测试。                                       | 统一 RAII 沙箱；年龄用 `max-1` 或注入时钟；构造不同 rank/中间条目；补 body 超时与 CheckMissedAlarms 失败用例。              | 遗留（A016 P3-24 同类/未收口）   | 测试          |
| P3-16 | `x.progress.md:6,1002,1142`；`w.study.md:104`；`README.md:118-121`；`w.study.md:32-61`                                                                                                                                                             | 6       | 根文档漂移：状态行仍称 PL033“接线待后续”；PL028 组头 12/12 实际 20 条；PL033 组头“4/4+3/3（01–07）”实际 10 条；`w.study` 仍写 47 条 time 向量（fixtures 已移除）；README/w.study 结构清单漏 `font_profile`、探针、`box_stack/interaction/list_scroll/motion/ring_glow/scroll_kit/text_metrics/tooltip` 等。                            | 组头改 20/20、10/10；删 47 向量或注明历史；结构清单补齐或标注“仅列主要模块”。                                               | 遗留                             | 文档          |
| P3-17 | `holidays.json:20,50-52,83-85,118-119`                                                                                                                                                                                                             | 1/12    | 假期跨度不一致：2024 端午仅 `06-10`，2025/2026 端午各 3 天；2027 端午/中秋仅 1 天，国庆 7 天。若按“法定假期跨度”口径，2024/2027 会少派生 chips；若按“法定当日”口径，2025/2026 又偏多。                                                                                                                                                 | 明确口径并统一所有年份；2027 官方排班公布后复核补齐；加数据来源注释。                                                       | 遗留（需验证）                   | 农历日历      |
| P3-18 | `ci.ps1:19-26,34`；`.github/workflows/rs-ci.yml:47-57`                                                                                                                                                                                             | 4/12    | 四关卡第 4 关（core 依赖树零 egui/eframe）在本地脚本与 workflow 各实现一份；`ci.ps1:34` 却写“同序执行四命令，不重复实现逻辑”。改 `--locked`/退出码/正则需双处同步。                                                                                                                                                                    | 让 workflow 直接调用 `pwsh rs/ci.ps1`，或抽出第 4 关脚本复用；同步注释。                                                    | 遗留                             | 配置体系      |
| P3-19 | `interface.rs:274-284,1436-1445`                                                                                                                                                                                                                   | 10/13   | `take_missed_alarms` 在 `parse_last_run` 失败时直接把 `last_run_at` 写成当前时刻并返回空 missed，全程无 warn；手编/旧档带小数秒或损坏字符串会被静默视为“无错过”，补提醒永久跳过。                                                                                                                                                      | 解析失败按“空串=首次运行 / 非空非法=损坏”分级，至少 warn 保留原值；可兼容本地小数秒/RFC3339。                               | 遗留                             | 闹钟服务/日志 |

### 二、参考级观察项（已归拢，2026-12-05）

> A017 的 21 行观察项已按“去重 / 永久 / 条件 / 修复”归拢：6 行含已有/部分覆盖（O2/O3/O7/O12/O14/O16）；8 行永久豁免、11 行条件豁免见本文「审计观察项豁免定案清单」；O14a/O6 已作为 FIX017.21/.22 修复。原文表格删除，避免文档内重复。

### 三、亮点

1. **A016 修复留存良好**：倒计时排序/错误文案、城市表自愈、Tick 不冻结、天气 2xx 分类、缓存原子写、字体静态化、键盘激活均在位，未发现功能回退。
2. **分层与 CI 仍强**：core 零 egui/eframe 第 4 关在位；`ci.ps1` ALL_GREEN，305 测试通过。
3. **错误策略继续收敛**：stale 文案按可重试源区分，缓存写失败只 warn，天气竞速失败降级路径完整。
4. **文档主链一致**：版本 0.6.7.10、u 文档基线、README 徽章、m.milestone 一致；本轮仅发现局部计数/结构清单漂移。

## 附录 A018：全量代码审计报告（第 18 轮，2026-12-05）

> 范围：`rs/crates/accel-core/src`、`rs/crates/accel-app/src` 全部源文件，`rs/config/static/*.json`，`rs/data/*.json`，Cargo/build/CI，根文档与 UI 文档；排除 `rs/target/`、`.archived/`、`.temp/`、`.agents/`、第三方依赖。
> 基线：HEAD `3f488f9`（V0.6.7.11）；上轮 A017 基线 `46a3fc9`（V0.6.7.10）。
> 方式：七组并行只读通读（core 基础 / interface+alarm+audio / weather+world / app 基础设施 / pages / widgets / 配置构建文档）+ 主会话 A017 回归复核、P2 亲核与跨组去重。
> 机器验证：`pwsh rs/ci.ps1` ALL_GREEN；312 测试（app 136 + bin 1 + core 175）。
> 状态：✅ 收口（FIX018：20 项修复 + 2 项条件豁免 + 1 项永久豁免；ci ALL_GREEN，318 测试，UI_SHOT 六页 ok）。
> 定案（2026-12-05）：FIX018.01/.04 条件豁免、.07 永久豁免，触发条件见「审计观察项豁免定案清单」；其余 20 项修复 + 收尾已完成。

### 零、上轮修复复核清单（A017）

| 上轮条目                 | 现状                                                          | 证据                                                                     |
| ------------------------ | ------------------------------------------------------------- | ------------------------------------------------------------------------ |
| FIX017.01 倒计时同帧     | ✅ 在位                                                       | `countdown.rs:1121` 校验在输入框之后；`evaluate_footer_draft` 与用例在位 |
| FIX017.03 天气日志       | ✅ 在位                                                       | `weather.rs:858-865` 走 `log_channel_failure`                            |
| FIX017.07 闹钟判重       | ✅ 新增/替换路径在位；⚠ 装载路径未收口（P3-3）                | `alarm.rs:347-353,486,530`；`from_value_list` 未去重                     |
| FIX017.08 闹钟页脚错误   | ✅ 在位                                                       | `alarm.rs:1011-1035` 限宽 + hover                                        |
| FIX017.10 退出超时日志   | ✅ 在位                                                       | `window.rs:549-555`                                                      |
| FIX017.12 注释族         | ✅ 主体在位；⚠ 消费方清单仍有漏项（P3-18）                    | `static_config/types/paths/file_io`                                      |
| FIX017.13 键盘 helper    | ✅ 在位；长按 repeat 见参考项                                 | `interaction.rs:8`；各控件已统一                                         |
| FIX017.14 半日 token     | ✅ 在位                                                       | `clock.rs:1125`；`ui.json:19`                                            |
| FIX017.16 测试/body 超时 | ✅ 主体在位；⚠ CheckMissed 用例只覆盖早退（P3-5）             | `weather.rs:1168-1204`；`interface.rs:2631-2661`                         |
| FIX017.17 根文档         | ✅ 计数/结构主链在位；⚠ 结构树仍有 assets/.logs 漂移（P3-19） | `x.progress.md:1002,1142`                                                |
| FIX017.19 CI             | ✅ 在位                                                       | `rs-ci.yml:38-39` 单一 `ci.ps1`                                          |
| FIX017.21/.22            | ✅ 行为/测试在位；⚠ 注释任务号错位（P3-16）                   | `world.rs:175`、`continents.rs:51`                                       |
| A017 永久/条件豁免       | ✅ 均保持                                                     | 未发现条件被触发的新证据                                                 |

**结论：无功能性回退；发现 3 处 A017 收口不完整（闹钟装载去重、CheckMissed 测试分支、注释任务号）。**

### 一、P0–P3 修复清单

**P0：无。P1：无。P2：1 条。P3：20 组。**

#### P2

| #    | 文件:行号                                                          | 类型 | 描述                                                                                                                                                                                                                                                                                                                                                                                                                             | 建议                                                                                                                       | 性质 | 影响面             |
| ---- | ------------------------------------------------------------------ | ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | ---- | ------------------ |
| P2-1 | `world_search.rs:983-1015`；`rs/assets/world_cache.sqlite` city 表 | 1/11 | `normalize_query` 只去空白、`'`、`-`、`.`、`’`，不折叠变音符号、`ü`、逗号、间隔号。种子 `name_en` 的 `São Paulo`、`Córdoba`、`Brasília`、`Bogotá`、`San José`、`Cancún`、`Malmö`、`Asunción`、`Medellín`、`Washington, D.C.` 与 `pinyin` 的 `ditelü` 无法被常见 ASCII 输入命中；境外 geocode 又被 `interface.rs:536` 限定 CN/HK/TW/MO，直接返回未找到。`sao paulo`、`cordoba`、`malmo`、`washington dc`、`ditelu` 可确定性复现。 | 对 query 与字段统一做 ASCII 折叠（变音符号→基字、`ü`→`u`/接受 `v`）并剥离全部标点；或为种子补 ASCII 别名；补上述检索用例。 | 新增 | 世界搜索/天气 hero |

#### P3

| #     | 文件:行号                                                                                                                                                                                                                                                                                                      | 类型     | 描述                                                                                                                                                                                                                                                                                                                                                 | 建议                                                                                                                               | 性质                                                                                                                     | 影响面                                                        |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| P3-1  | `rs/assets/world_cache.sqlite` city 表                                                                                                                                                                                                                                                                         | 1        | 三行 `country/admin1` 与代码/坐标/时区矛盾：根特（BE）写“美国·缅因州”、塞维利亚（ES）写“南非·林波波省”、卢塞恩（CH）写“南非·夸祖魯-納塔爾省”；另有 11 行 `admin1` 简繁混用。                                                                                                                                                                         | 修正三行国家/省份；统一 admin1 简繁；补 seed 一致性测试（country_code ↔ country/admin1/tz/coords）。                               | 新增                                                                                                                     | 世界时钟/GUI                                                  |
| P3-2  | `w.study.md:170`；`u.UI_GLOSSARY.md:207`；`world_search.rs:355-377`                                                                                                                                                                                                                                            | 6/1      | 文档称“搜索仅保留人口 ≥5 万”，但内置 291 城直接返回、不过 `passes_city_filter`，表中存在费尔南多·迪诺罗尼亚 3100、基里蒂马蒂 6367、帕果帕果 11500 等低人口条目。                                                                                                                                                                                     | 文档限定为“geocoding 候选”，或注明内置表为 curated 极端时区例外；补断言/说明。                                                     | 新增                                                                                                                     | 文档/世界搜索                                                 |
| P3-3  | `alarm.rs:623-666`；判重键 `:347-353`                                                                                                                                                                                                                                                                          | 1/2/4/11 | FIX017.07 只规范新增/替换；`from_value_list` 装载时不按 `(HH:MM, trim label)` 去重，旧档 `"起床"`/`"起床 "`、`"09:00:00"`/`"09:00"` 可同时保留，同分钟双铃声。                                                                                                                                                                                       | 装载后按 `same_alarm_key` 规范化去重（保留首条并 warn 计数），或装载期统一归一落盘；补旧档重复用例。                               | 遗留（FIX017.07 不完整）                                                                                                 | 闹钟服务                                                      |
| P3-4  | `alarm.rs:126-142,153`；`pages/alarm.rs:876-901,973-996`                                                                                                                                                                                                                                                       | 1/6/11   | 空/纯空白标签可落盘：UI `alarm_add_error` 不校验标签，`from_draft`/`from_json_value` 接受空串；列表/系统通知会出现无标题闹钟。Python 旧对话框为空标签回退“新闹钟”，当前未移植。                                                                                                                                                                      | 产品确认空标签策略；UI 预检拒绝，或 core 统一回退“新闹钟”；装载同口径；补用例。                                                    | 遗留（需产品确认）                                                                                                       | GUI/闹钟服务                                                  |
| P3-5  | `interface.rs:2631-2661`                                                                                                                                                                                                                                                                                       | 10       | FIX017.16 的 `check_missed_alarms_io_failure_pushes_false_and_changes` 用目录作为配置路径，只命中 `parse_last_run` 失败早退分支；未覆盖“missed 非空 → 删卡 → 保存失败”主分支，事件顺序无锚定。                                                                                                                                                       | 先写可解析 `last_run_at` + 可命中闹钟，再让写入失败；断言单次卡删除、`ConfigSaved(false)` 先于 `AlarmsChanged`。                   | 遗留（FIX017.16 不完整）                                                                                                 | 测试/闹钟                                                     |
| P3-6  | `settings.rs:166,245-250`                                                                                                                                                                                                                                                                                      | 1/11     | 旧档缺 `world_hero_city` 且 `world_pins:["东京","北京"]` 时，hero 默认取 base 首项“北京”，而 PL028/字段文档要求 pins 首项“东京”；现测试只覆盖 pins 无北京的情形。                                                                                                                                                                                    | `from_json_value` 先解析 pins，raw hero 缺失时取 `world_pins.first()`；补 `["东京","北京"]` 用例，或产品确认 base 优先并同步文档。 | 遗留（PL028）                                                                                                            | 配置/天气/世界                                                |
| P3-7  | `settings.rs:54,62,65,68,71,74,77`                                                                                                                                                                                                                                                                             | 5/6      | FIX015.08 删除 `UserConfig` 的 `Deserialize` 后，5 处 `#[serde(default)]` 仍留在仅 `Serialize` 的结构上；字段注释仍写“PL012 落地 Alarm 强类型”，实际 `Vec<Value>`；`UserConfigRaw` 11 处 `Option` 字段的 default 也冗余。                                                                                                                            | 删 5 处死属性；字段注释改“JSON 透传，强类型在 AlarmManager”；可选清理 Raw 冗余 default。                                           | 遗留（A010 #16/FIX015.08）                                                                                               | 配置/文档                                                     |
| P3-8  | `window.rs:514-524,570-574,810-811`                                                                                                                                                                                                                                                                            | 1/13     | 关闭到托盘只置 `window_hidden`/`Visible(false)`，不保存几何；之后托盘 Quit 因 hidden 跳过 `SetWindowGeometry`，重启回旧位置/尺寸。                                                                                                                                                                                                                   | 隐藏前缓存或立即保存最后一次 outer/inner；退出优先用缓存；补“移动→隐藏→托盘退出→重启”测试。                                        | 遗留（FIX015.17 副作用）                                                                                                 | 配置/主流程                                                   |
| P3-9  | `bus.rs:497`                                                                                                                                                                                                                                                                                                   | 10/13    | `while let Ok(evt) = evt_rx.try_recv()` 丢弃 `Disconnected`；core 主循环 panic/异常退出时 UI 继续运行但 Tick/闹钟/天气/保存回执永久停止，无警告。                                                                                                                                                                                                    | 显式匹配 `Disconnected`，非退出流程 warn 一次并触发退出/提示；补事件发送端 drop 测试。                                             | 新增                                                                                                                     | 主流程/日志                                                   |
| P3-10 | `window.rs:280-282`；`hotkey.rs:58-75`                                                                                                                                                                                                                                                                         | 9        | `tray.is_some()                                                                                                                                                                                                                                                                                                                                      |                                                                                                                                    | hotkeys.is_some()` 把“manager 成功但两键均注册失败”的空热键句柄当成有平台事件；无托盘且热键被占用时空闲从 1s 提到 5fps。 | 暴露 `HotkeyHandles::has_any()`，按实际注册键位收紧重绘节奏。 | 遗留（FIX013.13 未覆盖） | GUI/性能 |
| P3-11 | `pages/world.rs:1099-1119`；`window.rs:1690-1701,1729-1734,949-951`                                                                                                                                                                                                                                            | 9/10     | 世界页测试每进程建 `.temp/world_page/<pid>`，只删其它 pid、不删当前 pid，且会误删并发测试进程正在使用的库；`startup_snapshot_pulled` 临时目录落 `target/debug/deps/.temp/startup` 并使用默认 `WeatherClient` 磁盘缓存，未完全沙箱。                                                                                                                  | 世界页改 RAII/结束清理当前 pid，不删他人目录；启动快照测试改项目 `.temp` 并注入 weather cache。                                    | 遗留（A016 P3-24/A017 P3-15）                                                                                            | 测试                                                          |
| P3-12 | `window.rs:1182-1201`                                                                                                                                                                                                                                                                                          | 10/11    | `ACCELWORLD_TEST_POS` 解析在 `if ui_shot_dir.is_some()` 内；只设 TEST_POS+EXPECT_POS 时位置被静默忽略，探针报假偏差。                                                                                                                                                                                                                                | 解析移到 UI_SHOT 分支外；TEST_POS 纳入 test_no_save 自动豁免；补“仅 TEST_POS 生效”测试。                                           | 遗留（PL018.01）                                                                                                         | 测试/探针                                                     |
| P3-13 | `pages/weather.rs:191-198` 配 `:72-75`                                                                                                                                                                                                                                                                         | 1/布局   | `cost()` 首项用 `gap.max(top_pad)`，但页面实际只 `add_space(gap - top_pad)`（顶部 pad 已由 Frame 扣除）；按 `available_height` 规划时多算 top_pad=10px，可能在 7/6 日或 gap 边界提前降档。                                                                                                                                                           | 首项改 `(gap - top_pad).max(0.0)`，或把 `viewport_h + top_pad` 传入求解器；补边界用例/视觉走查。                                   | 遗留（需验证）                                                                                                           | GUI                                                           |
| P3-14 | `pages/world.rs:722-726,764-800`；`pages/mod.rs:66-72`                                                                                                                                                                                                                                                         | 1/UX     | 搜索候选弹层无外点关闭、无弹层自身 Esc；Esc 走全局逻辑直接关整个抽屉，再进入又因 A017 O15 条件重开旧弹层。                                                                                                                                                                                                                                           | 弹层增加外点/Esc 关闭；Pages Esc 分支先检查搜索状态并只清弹层；同步文档。                                                          | 遗留（与 O15 同弹层不同缺口）                                                                                            | GUI                                                           |
| P3-15 | `widgets/empty.rs:25-30`；`u.UI_GLOSSARY.md:181,320`；`u.UI_MAP.html:3893`；`w.study.md:150`                                                                                                                                                                                                                   | 1/6      | `empty::min_height` 实际 15.5+11.5+5+2×10=52.0；正式文档统一写 54.0，调用方以 52 为阈值，52–53px 提前显示空态。                                                                                                                                                                                                                                      | 以 52.0 为准更新文档，或补 2px 设计并同步代码；补 `min_height` 断言。                                                              | 遗留                                                                                                                     | GUI/文档                                                      |
| P3-16 | `world.rs:175`；`continents.rs:51`                                                                                                                                                                                                                                                                             | 6        | FIX017 任务号错位：world painter 注释写 FIX017.22（实际 .21），continents 测试写 FIX017.23（实际 .22）；`x.progress.md:1418-1419` 与 `z.plan.md:4687` 为 .21/.22。                                                                                                                                                                                   | 分别改为 FIX017.21、FIX017.22；`rg` 对账。                                                                                         | 回归（A017 引入）                                                                                                        | 文档                                                          |
| P3-17 | `window.rs:900-903,1008-1015,1076-1080`；`weather.rs:1171`；`world_search.rs:1203`；`text_metrics.rs:4-7`；`list_scroll.rs:77`                                                                                                                                                                                 | 6        | import 规范：windows 平台函数内 `use windows::...`；两个测试函数内 `use`；`text_metrics` std/egui 顺序反；`list_scroll` `draw_scroll` 内 `use std::sync::atomic`。                                                                                                                                                                                   | 全部上提到模块/测试顶部；windows 导入加 `#[cfg(windows)]`。                                                                        | 遗留                                                                                                                     | 代码规范                                                      |
| P3-18 | `static_config.rs:148-151`；`types.rs:285`；`paths.rs:23-24`；`file_io.rs:156,166`；`bus.rs:2,388`；`logging.rs:154`；`alarm_text.rs:18`；`Cargo.toml:38-44`；widgets 说明区（switch/list_scroll/empty/text_fit/text_metrics/field/toast）；`weather_codes.rs:127`；`world_search.rs:277`；`interface.rs:2664` | 6        | 源码注释/说明区/消费方清单漂移：Static 漏 `rate_strip`；types 漏 `world_search`；paths/file_io 消费方不完整；bus 仍写 `update()`；CmdQueue::new/crash_file_name 缺 `///`；alarm_text 空路径注释与行为不符；Cargo 说明漏 egui_plot；widgets 说明区多处过期；weather_codes 漏 app `kind()`；`sync_seed_table_impl` 缺 `///`；测试注释“六个”实际 5 条。 | 一次批量订正；`rg` 对账；补 `///`。                                                                                                | 遗留+回归（FIX017.12 漏项）                                                                                              | 文档/跨模块                                                   |
| P3-19 | `u.UI_MAP.html:4137-4138`；`u.UI_GLOSSARY.md:141-142`；`z.plan.md:336,338`；`README.md:112,125-126`；`w.study.md:37,65-66`                                                                                                                                                                                     | 6        | UI/根文档：u map 盘下读数仍写 `h_latin` 且“固定读数盒”，代码为 `h_digit` 按档位现算；GLOSSARY 两条 C10 重号；z.plan 连续两行“附录（审计报告归档区）”；README/w.study 结构树 assets 重复、`.logs` 画在 `rs/` 根。                                                                                                                                     | 统一 `h_digit`/按档位现算；C10→C11；删重复标题；合并 assets、注明 `.logs` 为运行期 exe 同目录。                                    | 遗留+回归（PATCH002 文档未保持）                                                                                         | 文档                                                          |
| P3-20 | `.github/workflows/rs-ci.yml:20-38`                                                                                                                                                                                                                                                                            | 7/12     | job 未声明 `permissions: contents: read`；`actions/checkout@v4`/`cache@v4` 仅 major tag 未 SHA pin；默认 GITHUB_TOKEN 权限依赖仓库设置（需验证）。                                                                                                                                                                                                   | 增加 job 级 `permissions: contents: read`；actions 固定完整 SHA。                                                                  | 遗留                                                                                                                     | CI/安全                                                       |

### 二、参考级观察项

| 文件:行号                                                                                                                                      | 观察                                                                                                                          | 回落理由                                                                        |
| ---------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `interface.rs:285-290`；`:292-299`                                                                                                             | `take_missed_alarms` 分两次锁 alarms；早退路径保存旧 config；保存成功→事件发送间崩溃会永久丢补提醒                            | 主循环单写者；微秒级崩溃窄窗；FIX015.04 已定“先落盘防重复补提醒”                |
| `interface.rs:434-455,1088-1097`                                                                                                               | `AddWorldCityEntry` 预检 trim 空名，方法用 `is_empty()`；带空白名称可绕过内置分支以自定义身份落库；预检对内置名也要求 tz 合法 | 正常候选来自本地表/parse_geocode；仅手编/异常缓存可达                           |
| `weather.rs:366,591,738-743`                                                                                                                   | 内存天气缓存按城市插入，过期不主动删除                                                                                        | 单条数据小、城市数有限；未实测内存压力                                          |
| `weather.rs:769,779`                                                                                                                           | 异步 `fetch_by_city` 内直接 `std::fs` 读写磁盘缓存，未 `spawn_blocking`                                                       | 文件小、30 分钟一次；无实测卡顿                                                 |
| `world_search.rs:457-464,604-638`                                                                                                              | `store_candidates` 复用 `valid_geocode_entry`，`add_custom` 不复用；PPL/人口/国家过滤只在 interface                           | 当前唯一生产来源是 parse_geocode；防御性 API 收口                               |
| `world_search.rs:341-347`                                                                                                                      | 迁移 CN/HK/TW/MO 时 `pinyin_of` 空串会覆盖已有 `name_en`                                                                      | 当前 language=zh 返回中文；仅旧/手编 custom 可达                                |
| `weather_codes.rs`；`pages/weather.rs:11,405,757`                                                                                              | `kind(2)=Clear` 与数据表 icon 语义并存；app 只用 kind                                                                         | 视觉分类取向 + parity DTO 保留；无功能错误                                      |
| `widgets/text_ink.rs:148-183`；`digits.rs:15-27,96-118`；`list_scroll.rs:122-127`                                                              | font atlas 克隆、逐字 layout、每帧 ID 字符串分配                                                                              | A015/FIX015.20、A014 P3-12 条件域；无 FPS 热点证据                              |
| `widgets/ring_glow.rs:531-533,656-664`                                                                                                         | 刻度 quad pad/edge 固定，未随 dial scale                                                                                      | 外观/算法常量；AGENTS 只强制 paint_dot；大表盘需截图复核                        |
| `widgets/toast.rs:71-73`；`motion.rs:22-38`；`toast.rs:41-50`                                                                                  | toast 堆叠可越界；脉冲无 request_repaint；reduce 仍 16ms 唤醒                                                                 | 低频/视觉细节；无状态错误                                                       |
| `bus.rs:569-586`；`bus.rs:66-67`；`bus.rs:349-363`                                                                                             | 每个 ConfigSaved 同步重拉配置/SQLite；天气 map 不淘汰；副作用线程无 catch_unwind                                              | 非逐帧；城市数有限；平台 API 均返回 Result                                      |
| `window.rs:339-342`；`:1183-1189`；`:1007-1061`；`main.rs:39-43`                                                                               | 切城同步读缓存；UI_SHOT geometry 未校验 finite/正数；截图 buffer i32 乘法；FPS 探针忽略 CONFIG_FILE                           | 低频/探针专用；正常产品路径不触发                                               |
| `file_io.rs:109,115-126`；`paths.rs:9-14`；`settings.rs:154-160`；`day_cache.rs:42-50`；`chinese_calendar.rs:154-179`；`countdown_input.rs:22` | tmp 仅 pid、exe_dir 回退 "."、空 pins 无日志、旧日缓存不删、农历 expect/无上限、死检查                                        | 单线程写/安装态绝对路径/手改配置/缓存非数据源/正常时钟不触发；A017 相关豁免维持 |
| `pages/mod.rs:66-72`；`countdown.rs:119-128,724-743`；`alarm.rs:987-999`；`world.rs:823-834,760-767`                                           | ESC repeat 两步、春节当天 hero、中国结 tooltip、闹钟 pending 多发送、长地名无 fit、弹层动画超宽                               | 平台重复语义/产品未定义当天文案/条件域/视觉瞬态；无数据损坏                     |
| `pages/world.rs:100-106,1093`；`weather.rs:470-472,551-556,566-612`                                                                            | 每行 3 次 city_time/now、说明区不精确、短数据留空、3 位温度 debug_assert                                                      | A017 O14b/A014 P3-12/FIX016.27/A016 P3-22 条件域                                |
| `audio.rs:17-31,47-66,72-96`                                                                                                                   | 静态流热插拔/多闹钟叠加/播放失败无回退                                                                                        | A017 O17/FIX016.21 条件豁免维持                                                 |

> A018 观察项 O6（ASCII 自定义名 name_en 守卫）与 O2（AddWorldCityEntry trim/tz 预检）已顺手修为 `FIX018.23/.24`；其余按永久/条件归拢，见豁免表。

### 三、亮点

1. **A017 修复留存良好**：倒计时同帧、天气日志/body 超时、闹钟判重、页脚错误、退出日志、键盘 helper、半日 token、CI 统一均在位，未发现功能回退。
2. **分层与 CI 稳定**：core 零 egui/eframe 第 4 关、单一 `ci.ps1` 入口；312 测试全绿。
3. **世界/天气链路继续收敛**：代理竞速、重试阶梯、缓存原子写、geocode 国家过滤、SQLite 自愈路径完整。
4. **文档主链一致**：版本 0.6.7.11 在 README/u/m.milestone/x.progress/z.plan 一致；本轮仅发现局部公式、编号与结构树漂移。

## 附录 PL035：应用图标管线——单 SVG 母版、多帧 ICO 与 exe/托盘图标收口（2026-12-05 立项/实施）

### 目标

把当前只有一个 32×32 `accelworld-tray.png` 的图标状态，升级为可复现的 Windows 图标体系：单一 SVG 母版（星环时计：金环 + 表盘 + 双针 + 右上星，内盘透明）→ 五 PNG + 多帧 ICO（首帧 64）→ exe 资源（RT_GROUP_ICON 32512）→ 窗口/任务栏/托盘按 DPI 取帧。

### 定案

- 不使用 AI 生成的 2048 原图作母版；`source.svg`（星环时计：金环 + 表盘 + 双针 + 右上星，内盘透明）是唯一源。
- 五 PNG：`32x32.png` / `64x64.png` / `128x128.png` / `128x128@2x.png` / `icon.png(512)`，全部由同一 SVG 渲染。
- ICO 帧序：`64 / 48 / 32 / 24 / 16 / 128 / 256`，首帧 64（防止任务栏 / Alt+Tab 放大首帧发糊）；全部同源。
- 托盘：`64x64.png`，与 CT/CP 的 `default_window_icon`（ICO 首帧 64）同口径；Windows 按 DPI 缩放。
- 文件图标：`icon.ico` 以 `RT_GROUP_ICON` 资源号 **32512** 嵌入 exe，Windows 按场景挑帧。
- 窗口/任务栏/Alt+Tab：`window_icon.rs` 从 exe 资源 `LoadImageW(32512, LR_DEFAULTSIZE)` 取原生帧，`ICON_BIG` + `ICON_SMALL` 同设。
- 源码保留：`source.svg` + `mk-icons.ps1` 入库；16/24/48 中间帧与预览落 `.temp/icons-build/`，不入库。

### 资产布局

```text
rs/assets/icons/
├─ source.svg          # 星环时计单母版（内盘透明）
├─ mk-icons.ps1        # SVG → PNG/ICO/预览（开发期，依赖 ImageMagick）
├─ 32x32.png           # 同一母版
├─ 64x64.png           # 同一母版（托盘）
├─ 128x128.png         # 同一母版
├─ 128x128@2x.png      # 256 同一母版
├─ icon.png            # 512 同一母版（窗口创建期）
└─ icon.ico            # 64/48/32/24/16/128/256（同源）
```

### 改动

- `rs/assets/icons/`：新增单 SVG、`mk-icons.ps1`、五 PNG、`icon.ico`；删除旧 `rs/assets/accelworld-tray.png` 与旧双母版。
- `source.svg`：星环分上半弧/下半弧——上半弧加 `ring-behind-clock` mask（表圈外圆 r=665 内隐藏，画在时钟前）表示背面；下半弧不加 mask、画在时钟之后，表示正面；表盘内部保持透明。
- `rs/crates/accel-app/Cargo.toml`：`[build-dependencies]` 增加 `embed-resource = "3.0"`。
- `rs/Cargo.toml`：`windows` features 增加 `Win32_System_LibraryLoader`（`GetModuleHandleW`）。
- `rs/crates/accel-app/app.rc`：`32512 ICON "icon.ico"`。
- `rs/crates/accel-app/build.rs`：`embed_resource::compile("app.rc", ParamsIncludeDirs([assets/icons])) + manifest_optional()`；`rerun-if-changed` 指向 ICO 与 `.rc`。
- `rs/crates/accel-app/src/platform/window_icon.rs`：Windows `LoadImageW` + `WM_SETICON` 双槽；非 Windows 空桩。
- `rs/crates/accel-app/src/window.rs`：`with_icon` 改 `icon.png(512)`；首次拿到 `titlebar_hwnd` 时调用 `apply_app_icon`；新增 ICO 帧序测试。
- `rs/crates/accel-app/src/platform/tray.rs`：托盘 PNG 改 `64x64.png`。
- `rs/crates/accel-app/src/platform/mod.rs`：装载 `window_icon`。

### 验证

- `pwsh rs/ci.ps1` ALL_GREEN；`icon_ico_frame_order` 通过。
- `cargo clean -p accel-app && cargo build -p accel-app` 后，`ExtractAssociatedIcon` 提取到新图标（32×32），证明 exe 资源已嵌入。
- 启动 app：任务栏 / Alt+Tab / 标题栏 / 托盘目测为新图标；托盘在 100% / 125% / 150% DPI 不糊。
- `WM_GETICON` 探针：`ICON_BIG` / `ICON_SMALL` 为当前 DPI 原生尺寸，不是首帧放大。

### 风险与回退

- `embed-resource` 是 build 期依赖，不进运行时树；`rc.exe` 由 MSVC 工具链提供。
- ImageMagick 仅重生成图标时需要；生成物已入库，CI 不调用脚本。
- Windows 图标缓存可能延迟：重建后必要时 `ie4uinit.exe -show` 刷新再目测。
- 回退：回滚 PL035 提交即可恢复旧 `accelworld-tray.png` 与旧窗口图标逻辑。

### 状态

- 2026-12-05：已收口——单一星环时计 SVG 母版、build 资源、窗口/托盘接线、ICO 测试已落；`ci.ps1` ALL_GREEN，319 测试；`ExtractAssociatedIcon` 与 `WM_GETICON`（40/20）验证通过；星环上下半弧已分层（上半背面 mask、下半正面不遮，表盘内透明）；托盘多 DPI 目测待用户桌面确认。

### 追加：时钟页飞天背景（2026-12-06）

- 资产：`rs/assets/art/flying-apsara-final.png`（1881×1254，3:2，alpha）。
- 定案：**cover**（铺满、居中裁切）；**不镜像**人物；固定画在 **full 客户区（含坞带）**，不随抽屉开合缩放/位移；透明度 **25%**（`layout.background_image_opacity=0.25`）。
- 坞带：不再铺 `window_bg`，背景从坞 pill 四周透出；坞 pill 自身 `card_bg` 实心，不透背景。
- 实现：`AppHandle::paint_background` 首次 `include_bytes!` + `image` 解码 + `ctx.load_texture`；`window.rs` 在 `full` 填充后、页面/坞之前按 `full` 画；时钟 stage Frame 透明，露出背景；抽屉仍在上层。
- 视觉副作用：人物在右侧，抽屉打开会盖住人物（用户接受，不镜像）。
- 验证：按用户要求**不跑测试**；`cargo build` 后 live 目测，后续调整。

## 附录 PL036：时钟页星点背景——120 随机星点 + 每轮 5 个六角星芒（2026-12-06 立项/实施）

### 目标

- 12 个写死星点 → 120 个随机星点。
- 固定 5 颗闪烁 → 每轮随机 5 颗，120 颗都有机会。
- CPU 同心圆 → GPU 单 draw call。
- 用背景 alpha 遮罩避开人物/飘带/祥云。

### 定案

#### 数量与轮换

- 星点数量：`clock_star_count=120`。
- 坐标：相对页面 `(fx, fy)`，首次绘制生成一次（`OnceLock`）。
- 窗口缩放/抽屉开合：按相对坐标跟随，不跳动。
- 随机种子：启动时间；同一次运行稳定，跨启动变化。
- 闪烁轮换：一轮 1800ms，每轮随机抽 5 个 id；下一轮重新抽，120 颗都有机会。

#### 渲染

- 模块：`widgets/star_glow.rs`。
- 绘制：一个 `PaintCallback` + 一次 `draw_arrays`。
- VBO：星点位置 + quad corner 静态上传。
- 闪烁：每轮 5 个 id 写 uniform，shader 判断，不逐星 CPU 判断。
- 呼吸/径向衰减/星芒：全部在 shader；CPU 只写 uniform。

#### 遮罩

- 背景 PNG 降采样为 256 宽的 alpha 纹理。
- 星点按 cover 映射采样背景 UV。
- `alpha > 0.05` → `discard`，不压在人物/飘带/祥云上。

#### 视觉

- 星色：`#C7D6F5`（原 `#2A3552` 深蓝不可见）。
- 基础星点：高斯核 `core_sigma=0.8px`，中心最亮、快速衰减；无 halo/星芒。
- 闪烁星：短 halo `sigma=1.6px / gain=0.5`。
- 六角星芒：三条轴 0/60/120°，`len=2.2 / width=0.4 / gain=0.4`，随 pulse 出现。
- 圆形 fade：`length(v_local)/half` 在 0.70..1.0 归零；quad `5.5×radius`。
- 禁止：`max(|x|,|y|)` 的方形 fade、宽平台 smoothstep、长尾 `exp(-d/σ)`。

#### 配置

| token                       | 值   | 用途               |
| --------------------------- | ---- | ------------------ |
| `clock_star_count`          | 120  | 星点数量           |
| `clock_star_alpha`          | 80   | 基础星点亮度       |
| `clock_star_core_sigma`     | 0.8  | 高斯核 sigma（px） |
| `clock_twinkle_count`       | 5    | 每轮闪烁数量       |
| `clock_twinkle_period_ms`   | 1800 | 轮换/呼吸周期      |
| `clock_twinkle_alpha_max`   | 240  | 闪烁峰值 alpha     |
| `clock_twinkle_radius_max`  | 1.8  | quad 尺寸基准      |
| `clock_twinkle_halo_sigma`  | 1.6  | halo sigma（px）   |
| `clock_twinkle_halo_gain`   | 0.5  | halo 强度          |
| `clock_twinkle_spike_len`   | 2.2  | 星芒长度 sigma     |
| `clock_twinkle_spike_width` | 0.4  | 星芒宽度 sigma     |
| `clock_twinkle_spike_gain`  | 0.4  | 星芒强度           |

### 改动

- `widgets/star_glow.rs`：新增 GPU 星点模块、VBO、遮罩纹理、轮换 id、Gaussian/halo/spike、圆形 fade。
- `pages/clock.rs`：`draw_stars` 只调 `paint_stars`；删除 CPU 同心圆。
- `ui.json`：新增星点/闪烁 token。
- `m.milestone.md` / `x.progress.md`：版本与任务同步。

### 验证

- `cargo build -p accel-app` 通过。
- shader 日志无编译/链接失败。
- live：120 点、每轮换 5 颗、六角星芒、遮罩避人、窗口/抽屉跟随。
- 参数不合适只调 token，不改代码。

### 修订记录（2026-12-06）

- 数量：12 个写死星点 → 120 个随机星点。
- 轮换：固定 5 颗 → 每轮随机 5 个 id。
- 渲染：CPU 同心圆 → GPU 单 draw call。
- 星色：深蓝 `#2A3552` → 浅蓝 `#C7D6F5`。
- 衰减：方形 `max(|x|,|y|)` fade → 圆形 `length()` fade。
- 星形：大而平均的指数光斑 → 高斯核 + 短 halo。
- 星芒：无 → **六角星芒**（0/60/120°）。
- 亮度：halo `0.25→0.5`、spike `0.2→0.4`、len `1.8→2.2`、width `0.35→0.4`、alpha `220→240`。
- 遮罩：新增背景 alpha 遮罩，星点避开人物/飘带/祥云。
- 配置：radius `2.6→1.8`、base alpha `64→80`，新增 core/halo/spike token。

### 状态

- 2026-12-06：已实施；待用户 live 走查。

## 附录 PL037：自动发版——tag 触发、VERSIONINFO 校验、绿色 zip 与 Alpha Release（2026-12-06 立项/实施）

### 目标

- 推送 `v*` tag 后由 GitHub Actions 自动构建 Windows 绿色包并创建 GitHub Release。
- 发布输入全部入库：`release/README.md` + `release/notes/v<X.Y.Z>.title.txt` + `release/notes/v<X.Y.Z>.md`。
- 本机只负责代码 / 文档 / commit / tag；构建、压缩、建 Release 全在云端。
- 首个发布：`v0.6.8`，按 Alpha / prerelease 发布。

### 定案

#### 版本与 tag 映射

| 项                                   | 值                                           |
| ------------------------------------ | -------------------------------------------- |
| 代码版本（`base.json`）              | 四段 `0.6.8.2`                               |
| Git tag                              | 三段 `v0.6.8`（= `v` + `base.json` 前三段）  |
| Release 标题                         | `天宫时计 V0.6.8 Alpha —— <摘要>`            |
| Release 类型                         | prerelease / Alpha                           |
| exe `FileVersion` / `ProductVersion` | `0.6.8.2`（完整四段）                        |
| zip 名                               | `AccelWorld_v0.6.8_win_x64.zip`              |
| zip 内容                             | `AccelWorld.exe` + `README.md`（根目录平铺） |

- tag 只取前三段；第四段修订号只进 exe VERSIONINFO 与 commit 标题。
- 版本单一来源仍是 `rs/config/static/base.json`；`rs/Cargo.toml` 的 crate 版本不参与发布判定。

#### 发布资产

```text
release/
├─ README.md                  # 随 zip 分发的中英双语使用说明（入库）
└─ notes/
   ├─ v0.6.8.title.txt        # 单行标题（入库）
   └─ v0.6.8.md               # Release 正文，中英双语，不得含 H1（入库）
```

- `.gitignore` 增 `release/*.exe`、`release/*.zip`、`release/*.sha256.txt`；README 与 notes 必须入库。
- workflow 只消费 notes，不生成文案；缺文件 / 格式不符在构建前失败。

#### VERSIONINFO

- `build.rs` 读 `base.json` 的 `version`，拆成四段数字。
- 在 `OUT_DIR` 生成 `version.rc`：
  - `FILEVERSION 0,6,8,2` / `PRODUCTVERSION 0,6,8,2`
  - `FileVersion "0.6.8.2"` / `ProductVersion "0.6.8.2"`
  - `OriginalFilename "AccelWorld.exe"` / `InternalName "AccelWorld"`
  - 字符串资源用 ASCII（`AccelWorld` / `pyapple12` / `MIT License`），避免 `rc.exe` 代码页问题。
- `app.rc` 增加 `#include "version.rc"`；`embed_resource` 的 include dirs 增加 `OUT_DIR`。
- 校验：workflow 读 `(Get-Item exe).VersionInfo.FileVersion.Trim()`，必须等于 `base.json` 的完整版本。

#### Workflow

新增 `.github/workflows/release.yml`：

- 触发：`push.tags: ["v*"]` + `workflow_dispatch`（输入已存在的 tag）。
- 权限：`contents: write`；并发组 `release-<tag>`，不取消进行中。
- 运行环境：`windows-latest`，`timeout-minutes: 60`。
- 动作固定完整 SHA（沿用 `rs-ci.yml` 的 checkout / cache pin），不退回 major tag。
- tag 走环境变量 `RELEASE_TAG: ${{ inputs.tag || github.ref_name }}`，不拼进 PowerShell 源码。
- 步骤：
  1. checkout tag
  2. 校验 tag 格式 `^v\d+\.\d+\.\d+$`
  3. 读 `rs/config/static/base.json` 的 `version`，校验 `tag == "v" + 前三段`
  4. 校验 `release/notes/<tag>.title.txt` 存在、单行、无 `#`、格式 `天宫时计 V<X.Y.Z>( Alpha)? —— <摘要>`
  5. 校验 `release/notes/<tag>.md` 存在、无 H1
  6. 校验 `release/README.md` 存在
  7. `pwsh -NoProfile -File ci.ps1`（工作目录 `rs/`）
  8. `cargo build --release --locked -p accel-app`
  9. 校验 exe `FileVersion` 等于完整版本
  10. 复制 `rs/target/release/accel-app.exe` → `release/AccelWorld.exe`
  11. `Compress-Archive` 只打 `AccelWorld.exe` + `release/README.md` → `release/AccelWorld_v0.6.8_win_x64.zip`
  12. 用 .NET `ZipFile` 断言 zip 只有两个根条目
  13. `Get-FileHash` 生成 `.sha256.txt`
  14. `gh release create <tag> <zip> <sha256> --verify-tag --prerelease --title <title> --notes-file <notes>`
- Alpha 发布必须带 `--prerelease`；不抢占 Latest。

#### 安全与回退

- 不使用个人 PAT；`GITHUB_TOKEN` + `contents: write`。
- tag 值只经环境变量进入脚本，避免 `${{ }}` 直接插值注入。
- 发布失败不产出半成品：校验步骤全部在构建前；zip 断言在发布前。
- 手工回退：本地 `cargo build --release --locked -p accel-app` → 复制 / 改名 → `Compress-Archive` → `gh release create`，使用同一份 notes。

#### README 改造

- 根 README 按 CapsulePulse 样式重排：语言切换、徽章行、中文版 / English 两整段、功能亮点、下载、快速上手、技术栈、开发、架构、项目结构、路线图、许可、同作者。
- 下载节链 `../../releases`，正文写资产名 `AccelWorld_v0.6.8_win_x64.zip`；徽章版本 = `base.json` 代码版本。
- `release/README.md` 随 zip 分发，中英双语，脚注版本随发版更新。

#### 快捷键暂停（2026-12-06 插入）

- 用户尚未确定最终快捷键方案，本版不注册任何全局热键。
- `base.json` 的 `shortcuts` 置为空对象；`shortcut_specs()` 返回空，`HotkeyHandles` 启动即无键可注册。
- `platform/hotkey.rs` 的注册/解析/轮询代码保留；未来确定键位后向 `base.json` 加回 `save` / `quit` token 即可恢复，不需要改代码。
- 托盘仍常驻，关闭按钮隐藏到托盘，托盘菜单「退出」仍可正常退出。
- `README`、`release/README.md`、`release/notes/v0.6.8.md` 移除 `Ctrl+S` / `Ctrl+Q` 宣传，并写明本版暂停全局热键。
- 测试调整：`shortcut_specs_empty_while_hotkeys_paused` 断言空配置；`register_and_poll_roundtrip` 对空配置跳过非空断言。

### CI 红灯（2026-12-06 定位并修复）

- 运行 `rs-ci` #47563387506（`1633fe1`）失败于 clippy 关卡。
- 原因：`rs/crates/accel-app/src/widgets/star_glow.rs:5` 模块注释 `//! GL 资源懒初始化；...` 紧跟在第 2–4 行的列表项后，无空行 / 缩进，触发 `clippy::doc_lazy_continuation`；`ci.ps1` 使用 `-D warnings`，直接失败。
- 修复：第 5 行前加一行空 `//!`，或在行首缩进；属注释排版修复，不改逻辑。
- 连带修复：`base.json` 已到 `0.6.8.2`，而 `rs/Cargo.toml` 仍为 `0.6.7`，会触发 `cargo_version_matches_base_json`（要求 Cargo 三段 = base.json 前三段）；本次把 workspace 版本同步到 `0.6.8`。
- 发版 workflow 会把 `ci.ps1` 作为门禁，必须先修 CI 再打 tag。

### 实施顺序

1. 修 CI：`star_glow.rs` 模块注释空行 + `rs/Cargo.toml` 版本 `0.6.8`，`pwsh rs/ci.ps1` 转绿。
2. 补 VERSIONINFO：`build.rs` 生成 `version.rc`，`app.rc` include，`cargo build -p accel-app` 后用 `VersionInfo.FileVersion` 验证。
3. 新增 `.github/workflows/release.yml` 与 `.gitignore` 发布产物规则。
4. 快捷键暂停：`base.json` `shortcuts` 置空，更新热键测试与 README/release 文档。
5. 本地模拟：`pwsh rs/ci.ps1` + `cargo build --release --locked -p accel-app` + zip 断言。
6. 提交并推送 main；打 annotated tag `v0.6.8` 并推送。
7. Actions 自动创建 prerelease；核对标题 / 正文 / 资产名 / SHA256 / Pre-release 标记。

### 验证

- `pwsh rs/ci.ps1` ALL_GREEN；319 通过（app 138 + bin 1 + core 180）。
- `cargo build --release --locked -p accel-app` 成功；`VersionInfo.FileVersion` / `ProductVersion` = `0.6.8.2`，`OriginalFilename` = `AccelWorld.exe`。
- 本地 zip 模拟：根目录只有 `AccelWorld.exe` + `README.md`，两条目断言通过，SHA256 生成。
- 真窗启动标题 `天宫时计 · V0.6.8.2`。
- `gh release view v0.6.8` 显示 prerelease、标题、正文、zip、sha256。
- 下载 zip 解压后双击可运行；首次启动在 exe 同级创建 `config/`、`.logs/`、`world_cache.sqlite`。

### 风险与回退

- 首次自动发版未经实战：若 workflow 在校验 / 打包 / 发布任一环节失败，按「手工回退」路径用同一份 notes 发布。
- exe 未签名 / SmartScreen / 杀软误报不由自动发版解决；README 与 notes 必须写明。
- `release/notes` 忘记入库会导致 tag 推送后立即失败；发布前用 `git ls-files release/notes` 核对。
- Actions 未 SHA pin 会引入供应链风险；沿用 `rs-ci.yml` 的完整 SHA。
- 回退发布：删除 Release 与 tag 后重推；不要复用已发布 tag。

### 状态

- 2026-12-06：已完成；方案、发布资产三件套、README 改造、CI 修复、VERSIONINFO、release workflow、快捷键暂停均已落地；已提交 / 推送 / 打 tag `v0.6.8`；Actions 发布 prerelease：https://github.com/pyapple12/AccelWorld/releases/tag/v0.6.8（`rs-ci` #47568926859 / `Release` #47568940703 均 success）。

## 附录 PL038：金圈跨日颜色过渡与多语言界面（2026-12-06 立项，V0.6.9.2 实施）

### 目标

- **先做 #17**：金圈跨日颜色从 `ring_end` 平滑过渡回 `ring_start`，不再硬切。
- **再做多语言**：UI 支持语言切换，首发简体中文 + English。
- 本附录顺序即实施顺序：**#17 收口后再进入多语言**，不把两个改动混在同一提交。
- 多语言子任务开工前按房规补 OpenSpec 提案；#17 可先独立做。

### 一、#17 金圈跨日颜色过渡（先做）

#### 现状

- `pages/clock.rs::day_progress` 在 24:00→00:00 从 1 回 0。
- `draw_ring` 直接 `spectrum_color(anchors, progress)`，跨日瞬间从尾色 `ring_end` 切回首色 `ring_start`。
- 厚度已有 `clock_dial_ring_fade_ms`（1000ms）平滑，颜色没有。

#### 定案：方案 A

- 日界 1 秒内，颜色从**上一帧颜色**（正常帧即尾色）直接插值到 `ring_start`。
- 使用**真实时间 1s**，复用 `clock_dial_ring_fade_ms`，与厚度动画同长；365× 下也可见。
- **不反向扫过全部色谱**：不要把进度从 1 动画到 0（那会快速经过 18/12/6 点颜色）。
- 复用 `widgets/motion.rs::lerp_color`（sRGB 线性插值），不另写颜色插值。
- 状态：`RingColorState` 存上一帧颜色 + 时间；`ClockPage` 仍是 unit struct，状态固定放 `ui.data`（稳定 `egui::Id` 键），不改页面结构。
- 边界：`reduce_motion` 时直接跳到 `ring_start`；窗口隐藏/恢复或跳帧超过 1s 时直接落到当前色，不做长动画；一次跨多天同样直接落色。
- 参数：颜色与厚度暂共用 `clock_dial_ring_fade_ms`（1000ms）；若后续需独立调参，再增 `clock_dial_ring_color_fade_ms`，本版不新增 token。
- 实现落点：`pages/clock.rs` 的 `draw_ring` / `RingColorState`；颜色插值复用 `motion::lerp_color`，状态与时间可注入测试。

#### 验收

- 中午/普通时段颜色不变。
- 跨日 1s 内从尾色平滑到首色，无硬切、无反向扫色。
- 365× 高倍率、窗口隐藏后恢复、跨日瞬间不闪烁。
- 减少动效时无 1s 动画；隐藏/恢复与跳帧直接落色；页面切换/抽屉开合后状态不丢。
- 单测：`ring_color_wraps_smoothly`、`ring_color_no_reverse_sweep`、`ring_color_stable_midday`、`ring_color_reduce_motion_snaps`。

### 二、多语言界面

#### 范围与默认

- **语言**：`zh-CN` + `en-US`；不提供日语（字体与翻译均不纳入）。
- **首次启动**：检测系统 UI 语言并**立即写入** `UserConfig.language`；`zh-*`（含 `zh-TW` / `zh-HK`）→ `zh-CN`，`en-*` → `en-US`，其他 → `en-US`。
- **检测实现**：app `platform/locale.rs` 用现有 `windows` crate 的 `Win32_Globalization`（`GetUserDefaultUILanguage` + locale 映射）；纯函数 `map_locale_tag(&str) -> Language` 可测；不新增 `sys-locale` 依赖。
- **启动顺序**：`AppHandle` 先读配置；无有效 `language` 时检测系统语言并写回配置；再构造 `UiState` / `get_ui_preferences()`，首帧直接使用最终语言，不闪错语言。
- **之后**：只读配置，不再跟随系统；用户手动切换后永久保存；旧档无 `language` 按首次启动处理；非法值回退 `en-US`；保存失败保持旧语言并提示。
- **不翻译**：用户输入（闹钟标签、倒计时名称、自定义城市名）。
- **盒型与布局**：英文标签沿用当前中文 `InkKind::Cjk` 文字盒/基线，不切 Latin；不改盒高、行高、坞宽、圆钮、页头高。布局几何零变化；英文垂直观感可能不适，暂接受，后续再议。
- **农历/节气/节日/初几**：`lunar_rust` 无英文 API；英文界面回退中文原文，不做翻译。

#### 词条架构

- 词条文件：`rs/config/static/i18n/zh-CN.json`、`en-US.json`。
- 加载器：`accel-core/src/i18n.rs`，`include_str!` 编译期嵌入 + `serde_json` 解析为扁平 key→string。
- **格式定案：JSON，不用 TS**：项目是 Rust/egui，无 TS 运行时；词条是数据，`serde_json` 已是依赖，与 `base.json` / `ui.json` / `holidays.json` 一致；`include_str!` 编译期嵌入。类型安全由 `t!` 宏 + `Keys` 常量/枚举 + 覆盖率测试保证，不引入 Node/TS 构建链。
- key 规范：点分小写，一文案一 key（`clock.title` / `dock.clock` / `settings.language` / `error.countdown.past`）。
- key 安全：`t!` 宏 + `Keys` 枚举；`Keys` 由 `accel-core/build.rs` 从 `zh-CN.json` 生成，禁止裸字符串 key；`accel-core` 增 `build-dependencies serde_json`（仅构建期）。
- JSON 校验：build.rs 生成 `Keys` 时用原始文本扫描重复 key；两份文件语法 / 覆盖率测试；解析失败 panic（构建/启动快速失败）。
- 回退：选中语言缺 key → `zh-CN`；两边都缺 → 返回 key + `warn`（测试期可 panic）。
- 占位符：`{city}` / `{count}` / `{days}` 统一 helper；禁止拼接翻译片段；英文复数固定走 `_one` / `_other`（如 `day_one` / `day_other`），中文不建复数。
- 覆盖率：扫描词条调用与两份 JSON，断言 key 集合一致；新增文案必须同时补中英。
- 语言偏好：`UserConfig.language`（`Option`/首启标记）+ `UiPreferences.language`；`FrontendCommand::SetLanguage` → `BackendEvent::LanguageChanged { language, saved }`；保存失败回滚旧值；词条编译期嵌入不读盘。

#### 英文文案规范与长度预算

- **总原则**：英文优先缩短；**不新增行、不加宽 dock/pill/圆钮/设置行、不改列数**；主标签不得靠 `text_fit` 截断。
- **盒型**：英文标签沿用 `InkKind::Cjk`（中文盒高/基线），数字仍 `Digits`；不引入 Latin 盒型迁移，布局几何零变化。
- **测量口径**：以 `text_ink` / `text_fit` 实测宽度为准，不按字符数拍脑袋；英文可能比中文宽 1.2–2×。
- **词条分类**：每个 key 标 `label / data / digit / tooltip / placeholder / error / empty`；预算表覆盖全部类别。
- **长句**：空态 ≤3 个词，错误 ≤4 个词；说明性长句只进 tooltip，不进主布局。
- **放不下时**：先改英文，不改布局；副文本/数据/城市长名可省略，主标签/按钮/页标题不可截断。

| 区域       | 建议英文                                                            | 上限 / 约束                                    |
| ---------- | ------------------------------------------------------------------- | ---------------------------------------------- |
| Dock 五页  | Clock / Timer / World / Weather / Alarm                             | 每项 ≤8 字符，单词优先；`Countdown` 用 `Timer` |
| Dock 齿轮  | Setup（tooltip Settings）                                           | 齿轮区宽 52，125% 下优先用短词                 |
| 抽屉页标题 | World / Countdown / Weather / Alarms / Settings                     | ≤12 字符；页头不得截断                         |
| 闹钟重复   | `1x / Mo / Tu / We / Th / Fr / Sa / Su`                             | 圆钮 ≤2 字符                                   |
| 天气指标   | Feels / Humidity / Wind                                             | 三列，每列 ≤8 字符                             |
| 设置行标签 | Theme / Motion / Proxy / Language / About / Version / Source / Font | 单行 ≤16 字符，不换行                          |
| 设置主题值 | `Midnight (Dark)`                                                   | 右值不得与左标签重叠                           |
| 倒计时单位 | `d / h / m`                                                         | hero 固定缩写；完整词只用于标签/tooltip        |
| 输入占位符 | Search city / Proxy / Label                                         | ≤16 字符，单行                                 |
| 时钟读数   | Day 001 / Accel / Real                                              | ≤8 字符                                        |
| 倒计时标签 | Left / Next festival                                                | ≤12 字符                                       |
| 快捷闹钟   | 15 min / 30 min / 1 h / 2 h                                         | ≤6 字符                                        |
| 天气周标题 | 7-day forecast                                                      | ≤14 字符                                       |
| 区块标题   | About / Weather                                                     | ≤8 字符                                        |
| tooltip    | Close / Settings                                                    | 可长，但单行                                   |
| 托盘/通知  | Show / Quit / Save failed                                           | 单行短句                                       |
| 关于尾签   | `AccelWorld`                                                        | ≤18 字符                                       |
| 按钮       | Add / Save / Delete / Cancel                                        | ≤7 字符                                        |
| 空态       | No data / No alarms / No targets                                    | ≤3 个词                                        |
| 错误       | Save failed / Network unavailable                                   | ≤4 个词                                        |
| 托盘       | Show / Hide / Quit                                                  | 单词优先                                       |
| 城市主名   | `name_en`，长名省略                                                 | 省略号；tooltip 全名                           |
| 城市副名   | `name`                                                              | 空间不足时隐藏                                 |

#### 文案迁移

- 时钟页：页头标签、周数/日期格式、盘下读数标签、倍率条端标、tooltip 迁词条；节日/节气/月相/财神/初几名称作为中文数据直接显示，不进英文词条。
- 数据字段：`TimeInfo.chinese_date` / `lunar_info` / `lunar_shichen` / `lunar_yi` / `lunar_ji` / `lunar_jieqi` / `lunar_festival` 整串保留中文；只翻译“农历/节气/宜/忌/财神/第 N 天”等标签。
- 倒计时：页头、hero、目标卡、表单标签/占位符/错误、删除确认、空态。
- 世界：页头、hero、列表、pin/删除 tooltip、搜索占位符/空态/错误、时区偏移。
- 天气：页头、指标标签、24h/周块、空态、代理提示。
- 闹钟：页头、快捷按钮、行卡、重复星期、表单、通知文案、补提醒。
- 设置/平台：页头、主题/动效/代理/语言/关于、托盘菜单 / tooltip、窗口标题、保存失败通知。
- 导航壳层：dock 五页标签、设置齿轮/tooltip、抽屉页标题、页头关闭 tooltip、品牌尾签；`window.rs::sidebar_label` / `pages/mod.rs::page_title` 合并为 `PageId → { dock_key, title_key }` 单源（允许 dock 用短词 `Timer`、页标题用 `Countdown`）。
- 产品名：`zh-CN` 用“天宫时计”，`en-US` 用“AccelWorld”；窗口标题、托盘、关于页、通知统一。
- 切换语言后重建托盘菜单、更新窗口标题、重绘全部页面；用户输入数据不翻译。

#### 错误文案与日志

- core 用户可见错误改为错误码 + 参数，由 app 查词条；不把原始错误内容塞进 UI。
- UI 只显示简短信息（`保存失败，请重试` / `网络不可用` / `输入无效`），不显示 path、URL、IO、`serde` / `reqwest` 原文。
- 日志：可恢复失败 `warn` 一条（操作 + 错误码）；完整 source chain 仅 `debug`；未预期/不可恢复才 `error`，不逐条刷屏。
- 协议面：`BackendEvent::WeatherFailed.reason`、`WorldCitySearchFailed.error` 等字段改为 `ErrorCode` + 参数；原始错误只写日志，不进事件；同步协议版本。
- 首发错误码清单：保存失败、网络不可用、输入无效、城市不存在、闹钟重复、倒计时过去时间；每个码对应中英短句。
- 日志级别：`base.json` 默认 `log_level=INFO`，完整 source chain 仅 `debug` 会被过滤；默认至少保留 `warn` 级短摘要，诊断时再开 DEBUG。
- 先盘点现有 `tracing::error!` 调用，只保留不可恢复/未预期；可恢复失败降为 `warn` / `debug`。

#### 数据本地化

- 世界城市：`zh-CN` 主名 `name`、副名 `name_en`；`en-US` 主名 `name_en`（空则回退 `name`）、副名 `name`；搜索仍支持中/英/拼音；geocode 在 `en-US` 传 `language=en`。
- 天气：`WeatherData.weather_code` 与 `DailyPoint.weather_code` 作为本地化键，`weather_codes` 增英文标签；`weather` / `description` 中文保留作回退/日志；24h 图无天气文字，七日行只用图标。
- 日期/星期/月份：用本地静态中英表（不引 `chrono` locale/新依赖）；中文数据保持原串，英文只替换标签与格式；农历/节气/节日/初几无英文 API，回退中文原文，不做翻译。
- 货币/数字/时区偏移：保持现有等宽数字槽宽，不因语言改变对齐。

#### 布局与字体

- **布局零变化**：英文沿用中文 `InkKind::Cjk` 盒型，不调盒高/行高/坞宽/圆钮/页头高；只检查宽度/溢出。
- 英文文案宽度变化：沿用文字盒 + `text_fit`；重点回归 560×420、960×720、1200×720。
- 设置页新增“语言”行后重算块高与高度跌落顺序。
- 抽屉页头、dock 标签、闹钟重复圆按钮、天气指标标签需英文宽度实测。
- 英文垂直观感可能因 CJK 盒高/基线显不适；本版接受，后续单独立项再议。
- 中/英均走 MiSans，不引额外字体。

#### 流程

- 多语言属功能开发，#17 完成后、多语言任务开工前按房规补 OpenSpec 提案；PL038 本附录作为方案基线。
- #17 为 P3 视觉修复，可先独立提交；多语言随后分阶段提交。

### 实施顺序

1. #17 金圈跨日颜色过渡 + 单测 + live 走查。
2. 多语言前置：OpenSpec 提案 + 词条盘点 / 术语表 + 英文文案长度预算。
3. i18n JSON 词条表 / build.rs `Keys` / 加载器 + 覆盖率 / 重复 key / 复数测试。
4. 错误码 / 短文案 / 日志分级（含 `BackendEvent` 协议面）。
5. 系统语言检测（`windows` `Win32_Globalization`）+ 首次启动持久化 + `Language` 枚举 + `UserConfig` / `UiPreferences` / `SetLanguage` / `LanguageChanged` + 设置入口。
6. 时钟页文案迁移（仅标签；农历等数据保留中文）。
7. 四抽屉页文案迁移。
8. 世界/天气数据本地化（geocode language、`name_en`、`WeatherData` / `DailyPoint` 天气码）。
9. 导航壳层 + 设置/托盘/窗口/通知文案 + 产品名 + 切换后重建。
10. 英文文案审校（按预算表 + CJK 盒型，先于布局）。
11. 布局/字体适配（几何零变化，只查宽度/溢出；不调盒高/行高/坞宽/圆钮）。
12. 测试 / 截图回归（含英文在 CJK 盒型下的溢出/截断）。
13. 文档 / 版本（登记英文垂直观感暂接受）。

#### 实施记录（2026-12-06，V0.6.9.2）

- i18n 加载器用 `t`/`tr` 函数（非 `t!` 宏），`Keys` 仍由 build.rs 生成；wire 名称以 `WorldCityCandidates.error` 为准。
- 英文天气表单独放 `rs/data/weather_codes_en.json`（码序与中文表一致），中文 `weather_codes.json` 不动。
- 语言切换端到端探针 `ACCELWORLD_TEST_LANG_TOGGLE=1`：双向切换、窗口标题与配置落盘均已验证。
- 截图走查：560×420、760×720、960×720、1200×720 中英各六页。
- 已知接受项：英文沿用 CJK 文字盒，垂直观感可能略偏。

### 已定案（2026-12-06 对齐）

- #17：`RingColorState` 固定放 `ui.data`；复用 `motion::lerp_color`；`reduce_motion` / 隐藏恢复 / 跳帧 >1s / 跨多天直接落色。
- 语言：`zh-CN` + `en-US`；首次启动检测并立即持久化；之后只读配置；手动切换永久保存；旧档无字段按首次启动；非法值回退 `en-US`；保存失败保持旧值并提示。
- 非中/英系统回退 `en-US`；`zh-TW` / `zh-HK` 按 `zh-CN` 显示；检测用 `windows` `Win32_Globalization`，不新增 `sys-locale`。
- 用户输入不翻译；农历/节气/节日/初几无英文 API，回退中文。
- 错误：`BackendEvent` 只出 `ErrorCode` + 参数，原始错误只进日志；UI 短句。
- 词条：JSON + build.rs 生成 `Keys`；英文复数 `_one` / `_other`；不用 TS。
- 英文文案：优先缩短，不新增行/不加宽；主标签不截断；空态 ≤3 词、错误 ≤4 词；导航壳层单源。
- 盒型：英文沿用中文 `InkKind::Cjk` 文字盒/基线，布局几何零变化；垂直观感暂接受，后续再议。
- 产品名：`zh-CN` 天宫时计，`en-US` AccelWorld。
- 前置：#17 完成后先补 OpenSpec，再开多语言任务。

### 状态

- 2026-12-06：立项（版本 V0.6.9.1）；#17 方案 A 已定；多语言按中/英、首次启动检测并持久化、`windows` 系统检测、JSON + build.rs `Keys`、错误码/短文案分离、英文长度预算与导航壳层、英文沿用 CJK 盒型/布局零变化、产品名分语言定案；多语言前置 OpenSpec 后续已补（`pl038-i18n`）。
- 2026-12-06：实施完成（版本 V0.6.9.2）；OpenSpec `pl038-i18n` 已建并校验；#17 + 13 项全部落地；测试 336 通过、clippy 零告警、560/760/960/1200 中英截图走查、语言切换探针双向通过；英文垂直观感为已知接受项。
- 2026-12-06：PL038.14 目测修订——语言行三按钮（系统/中文/英文；英文 SYS/CN/EN），System 每次启动跟随系统；设置读行去 clip、快捷胶囊总宽约束与英文缩写；天气城市名 28→20→16 跌落、超 10 字符省略 + hover；中文「加速」改「天宫」；天气底部 20px 留白。未跑测试，用户目测验收。
- 2026-12-06：PL038.15 目测回修——快捷闹钟恢复 `15 min / 30 min / 1 h / 2 h`，仅窄宽自适应间距/padding，正常宽度观感不变；空态虚线边框内缩 1px，修复宽度变化时底边虚线消失；其余保持。未跑测试，用户目测。
- 2026-12-06：PL038.16 闹钟细节——英文重复圆按钮 10px + Latin 盒（token `alarm_repeat_font_size_en`），中文不变；时间输入支持全角/半角、1–4 位数字与冒号简写，统一归一化为 HH:MM（`12`→`12:00`、`930`→`09:30`、`0920`→`09:20`、`9：12`→`09:12`）；未跑测试，用户目测。
- 2026-12-06：PL038.17 闹钟显示收口——重复圆按钮用 `top_for_center` 实际字墨居中；默认标签数据层保留“新闹钟”，显示/通知按当前语言映射（英文 New alarm），重复判定不随语言漂移。未跑测试，用户目测。
- 2026-12-06：PL038.18 数据默认值双语——天气失败 toast 城市显示名；世界搜索英文隐藏 country/admin1、大洲英文；新增 `holidays_en.json` 公共节日表，倒计时节日/hero/时钟 tooltip 英文名，节气与农历术语仍回退中文。未跑测试，用户目测。
- 2026-12-06：PL038.19 节日英文名缩短——公共节日表全改短词（New Year / Spring / Lantern / Qingming / Labor / Duanwu / Qixi / Ghost / Autumn / Double 9 / Laba / Xiaonian / NY Eve），避免倒计时节日条溢出；中文不变。未跑测试，用户目测。

## 附录 PATCH003：0.7.0 正式版发布收口（2026-12-09）

### 目标

1. release 构建切换 Windows GUI 子系统，双击 exe 不再弹控制台；debug 保留控制台。
2. N8（无障碍与高 DPI）按用户定案作废关闭，不排期、不开发。
3. 版本改为 0.7.0.1（tag v0.7.0），文档与发版文件更新到 0.7.0 已发版状态。

### 做法

- `main.rs`：`#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`。
- `base.json` 0.7.0.1；Cargo workspace 0.7.0；release 构建校验 PE `Subsystem=WindowsGui`。
- `m.milestone` 新增 0.7.0.1 段；N8 标作废关闭。
- README / AGENTS / w.study / u 文档 / x.progress / z.plan / release README + notes 同步 0.7.0。
- 日志仍写 exe 同目录 `.logs/`，配置写 `config/user_config.json`，城市缓存写 `world_cache.sqlite`。

### 状态

- 2026-12-09：完成；release 本地构建 `Subsystem=WindowsGui`；用户目测双击无控制台；未跑全量测试。
