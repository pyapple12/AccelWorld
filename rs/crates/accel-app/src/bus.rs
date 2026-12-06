//! 信号总线消费侧（z.plan 修订一新增件，前后端解耦的 app 侧半边）
//! UiState 持后端事实快照；Bus::drain 每帧消费事件逐一 apply；锁不跨帧

use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::mpsc::{Receiver, Sender};

use accel_core::interface::AppInterface;
use accel_core::types::{
    BackendEvent, ErrorCode, FrontendCommand, TimeInfo, UiPreferences, WeatherData,
};
use accel_core::world_search::WorldCityEntry;

use crate::i18n::{Keys, t};

/// 页面标识（导航五页 + 设置抽屉独立；默认时钟页）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PageId {
    #[default]
    Clock,
    Countdown,
    World,
    Weather,
    Alarm,
}

/// 导航固定序（PL013.09 五页序）
pub const PAGE_ORDER: [PageId; 5] = [
    PageId::Clock,
    PageId::Countdown,
    PageId::World,
    PageId::Weather,
    PageId::Alarm,
];

/// 设置页代理草稿（PATCH001：UI 输入态，不是后端事实）
#[derive(Debug, Clone, PartialEq)]
pub struct ProxyDraft {
    pub enabled: bool,
    pub server: String,
    /// 用户改过、尚未收到保存回执
    pub dirty: bool,
}

impl ProxyDraft {
    /// 从后端偏好快照初始化草稿
    pub fn from_prefs(prefs: &UiPreferences) -> ProxyDraft {
        ProxyDraft {
            enabled: prefs.weather_use_proxy,
            server: prefs.weather_proxy.clone(),
            dirty: false,
        }
    }
}

/// UI 状态：后端事实快照 + 页面交互态（草稿/焦点/动画）——PATCH001 注释订正
/// 后端事实字段由 drain 事件驱动；草稿字段仅 UI 所有，不得当作后端权威值
#[derive(Debug, Clone)]
pub struct UiState {
    /// 当前页
    pub current_page: PageId,
    /// 最新时间快照（Tick 驱动）
    pub time: Option<TimeInfo>,
    /// 当前倍率（RateChanged 驱动）
    pub rate: f64,
    /// 倍率合法区间
    pub rate_bounds: (f64, f64),
    /// 天气快照（city → 数据/失败原因）
    pub weather: HashMap<String, WeatherData>,
    pub weather_errors: HashMap<String, ErrorCode>,
    /// 在飞拉取集合（PL016.03：加载中指示——发 RefreshWeather 入集，收事件出集）
    pub weather_loading: std::collections::HashSet<String>,
    /// 应用内 toast 队列（PL016.07：保存失败/天气失败统一反馈层）
    pub toasts: Vec<Toast>,
    /// 减少动效开关（PL016.06 会话级——设置抽屉切换；默认关）
    pub reduce_motion: bool,
    /// 抽屉开合弹簧（PL016.06 medium：过冲滑入状态跨帧持有）
    pub drawer_spring: crate::tools::motion::Spring,
    /// 两步删除确认态（PL016.04：key + 武装时刻；4s 未确认自动解除）
    pub armed_delete: Option<(String, std::time::Instant)>,
    /// 闹钟列表快照（AlarmsChanged 全量回推）
    pub alarms: Vec<accel_core::alarm::Alarm>,
    /// 一次性快速闹钟目标（PL033：QuickAlarmStarted/Triggered 驱动；仅本次运行）
    pub quick_alarm_target: Option<chrono::DateTime<chrono::Local>>,
    /// 会话偏好（启动时拉取；ThemePref 仅存档——A008 #2 定案仅深色，app 侧零消费）
    pub prefs: UiPreferences,
    /// 设置页代理草稿（PATCH001：与后端事实 prefs 分离；FIX014.14：保存回执不再覆盖开着的草稿）
    pub proxy_draft: ProxyDraft,
    /// 设置抽屉开合（.10）
    pub settings_open: bool,
    /// 倒计时目标列表（ConfigSaved 后由 drain 重拉 iface 同步快照）
    pub countdown_targets: Vec<accel_core::settings::CountdownTarget>,
    /// 待确认的倒计时目标名（FIX015.23：列表出现同名后再清草稿）
    pub countdown_pending_add: Option<String>,
    /// 近期节日快照（后端 get_upcoming_festivals，启动/跨日刷新；前端只消费）
    pub festivals: Vec<(chrono::NaiveDate, String)>,
    /// 节日快照对应日期（跨日刷新门）
    pub festivals_date: Option<chrono::NaiveDate>,
    /// 下一个春节（默认 hero；后端农历域计算）
    pub spring_festival: Option<chrono::NaiveDate>,
    /// 倒计时加号草稿（页面临时输入态）
    pub countdown_draft_name: String,
    pub countdown_draft_at: String,
    /// PL019：空态 CTA 请求把焦点放到名称输入框（footer 消费后复位）
    pub focus_countdown_name: bool,
    /// PL019：列表添加后的 120ms 新行淡入（key = countdown/world/alarm）
    pub list_pulse: Option<(String, std::time::Instant)>,
    /// 世界时钟常驻城市（ConfigSaved 后由 drain 重拉）
    pub world_pins: Vec<String>,
    /// 世界时钟 hero 城市（PL028）
    pub world_hero_city: String,
    /// 世界时钟自定义城市（SQLite custom_city 快照）
    pub world_custom_cities: HashMap<String, WorldCityEntry>,
    /// 世界城市搜索输入/结果（PL028）
    pub world_search_query: String,
    pub world_search_results: Vec<WorldCityEntry>,
    pub world_search_error: Option<ErrorCode>,
    pub world_searching: bool,
    /// 搜索轮次：每次发起搜索 +1，用于重置弹层滚动位置
    pub world_search_seq: u64,
    /// 闹钟自定义添加草稿
    pub alarm_draft_label: String,
    pub alarm_draft_time: String,
    /// 添加失败内联提示（FIX013.17：格式/上限/重复；None=无错误）
    pub alarm_draft_error: Option<crate::pages::alarm::AlarmAddError>,
    /// 待后端确认的添加草稿（FIX014.13：同 time+label 出现在 AlarmsChanged 后才清）
    pub alarm_pending_add: Option<(String, String)>,
    /// SaveNow 专用回执 ID（FIX014.4：只有匹配退出请求 ID 才放行 Close）
    pub save_now_done: Option<u64>,
}

impl UiState {
    /// 世界常驻城市视图（只读借用）
    pub fn world_pins_view(&self) -> &[String] {
        &self.world_pins
    }

    /// 当前天气城市（hero 优先，空 hero 回退 last_city）——FIX013.09 toast 过滤依据
    pub fn current_weather_city(&self) -> &str {
        if self.world_hero_city.is_empty() {
            &self.prefs.last_city
        } else {
            &self.world_hero_city
        }
    }

    /// 天气失败事件是否属于当前城市（旧 hero 重试链的失败不弹 toast）
    pub fn is_current_weather_city(&self, city: &str) -> bool {
        self.current_weather_city() == city
    }

    /// 两步删除武装超时解除（FIX011.03 单源：三页原复制粘贴块收拢；
    /// 时长 motion.armed_timeout_ms token——原 4s 字面量三处硬编码）
    pub fn armed_delete_tick(&mut self) {
        if let Some((_, at)) = &self.armed_delete
            && at.elapsed().as_millis() as f32 >= crate::theme::motion_ms("armed_timeout_ms")
        {
            self.armed_delete = None;
        }
    }
}

impl Default for UiState {
    /// 默认快照（倍率/偏好取 base.json token 单源；time 待首个 Tick 填充）
    fn default() -> Self {
        let base = accel_core::static_config::Static::get();
        UiState {
            current_page: PageId::default(),
            time: None,
            rate: base.base_f64("default_rate"),
            rate_bounds: (base.base_f64("rate_min"), base.base_f64("rate_max")),
            weather: HashMap::new(),
            weather_errors: HashMap::new(),
            weather_loading: std::collections::HashSet::new(),
            toasts: Vec::new(),
            reduce_motion: false,
            drawer_spring: crate::tools::motion::Spring::new(0.0),
            armed_delete: None,
            alarms: Vec::new(),
            quick_alarm_target: None,
            prefs: UiPreferences {
                theme: base.base_str("default_theme").to_string(),
                last_city: base.base_str("default_city").to_string(),
                world_hero_city: base
                    .base_str_list("default_world_pins")
                    .first()
                    .copied()
                    .unwrap_or("")
                    .to_string(),
                weather_use_proxy: base.base_i64("default_weather_use_proxy") != 0,
                weather_proxy: base.base_str("default_weather_proxy").to_string(),
                language: accel_core::types::Language::ZhCn,
                language_mode: accel_core::types::LanguageMode::System,
            },
            proxy_draft: ProxyDraft {
                enabled: base.base_i64("default_weather_use_proxy") != 0,
                server: base.base_str("default_weather_proxy").to_string(),
                dirty: false,
            },
            settings_open: false,
            countdown_targets: Vec::new(),
            countdown_pending_add: None,
            festivals: Vec::new(),
            festivals_date: None,
            spring_festival: None,
            countdown_draft_name: String::new(),
            countdown_draft_at: String::new(),
            focus_countdown_name: false,
            list_pulse: None,
            world_pins: Vec::new(),
            world_hero_city: String::new(),
            world_custom_cities: HashMap::new(),
            world_search_query: String::new(),
            world_search_results: Vec::new(),
            world_search_error: None,
            world_searching: false,
            world_search_seq: 0,
            alarm_draft_label: String::new(),
            alarm_draft_time: String::new(),
            alarm_draft_error: None,
            alarm_pending_add: None,
            save_now_done: None,
        }
    }
}

impl UiState {
    /// 后端事件 → 状态快照更新（枚举 match，逐变体消费）
    pub fn apply(&mut self, evt: BackendEvent) {
        match evt {
            BackendEvent::Tick(info) => self.time = Some(info),
            BackendEvent::WeatherUpdated { city, data } => {
                self.weather_errors.remove(&city);
                self.weather.insert(city.clone(), data);
                self.weather_loading.remove(&city);
            }
            BackendEvent::WeatherFailed { city, reason } => {
                // PL016.03（审核 #2）：失败保留旧值（磁盘缓存回退语义）——旧实现
                // 清数据致断网刷新一次即整页空白；错误角标与数据并存
                self.weather_errors.insert(city.clone(), reason);
                self.weather_loading.remove(&city);
            }
            BackendEvent::WorldCityCandidates {
                query,
                results,
                error,
            } => {
                if query == self.world_search_query {
                    self.world_search_results = results;
                    self.world_search_error = error;
                    self.world_searching = false;
                }
            }
            BackendEvent::AlarmTriggered(alarm) => {
                tracing::info!("闹钟触发: {}（{}）", alarm.label, alarm.time);
            }
            BackendEvent::QuickAlarmStarted { target } => {
                tracing::info!(
                    "一次性快速闹钟开始计时: {}",
                    target.format("%Y-%m-%d %H:%M:%S")
                );
                self.quick_alarm_target = Some(target);
            }
            BackendEvent::QuickAlarmTriggered { target } => {
                tracing::info!("一次性快速闹钟到点: {}", target.format("%Y-%m-%d %H:%M:%S"));
                self.quick_alarm_target = None;
            }
            BackendEvent::QuickAlarmCancelled => {
                tracing::info!("一次性快速闹钟已重置");
                self.quick_alarm_target = None;
            }
            BackendEvent::MissedAlarms(list) => {
                tracing::info!("启动补提醒: {} 个闹钟", list.len());
            }
            BackendEvent::AlarmsChanged(list) => self.alarms = list,
            BackendEvent::ConfigSaved(_) => {}
            BackendEvent::LanguageChanged { mode, language, .. } => {
                self.prefs.language_mode = mode;
                self.prefs.language = language;
            }
            BackendEvent::SaveNowDone { request_id, ok } => {
                // FIX015.16：只有成功回执才放行退出；失败走超时兜底并留 error
                // 0 = 热键/调度保存，不参与退出等待；不能覆盖已到账的退出 ID
                if request_id != 0 && ok {
                    self.save_now_done = Some(request_id);
                }
                if !ok {
                    tracing::error!("SaveNow 落盘失败: request_id={request_id}");
                }
            }
            BackendEvent::RateChanged(rate) => self.rate = rate,
            // A005 #19：拒绝事件只记日志——rate 由 drain 侧回拉权威值修正（乐观更新回退）
            BackendEvent::RateRejected(rate) => {
                tracing::warn!("倍率 {rate} 被后端拒绝，UI 将回拉权威值");
            }
        }
    }

    /// 下一重绘截止：Tick 间隔与空闲兜底取小（空闲 1s 兜底 + Tick 节奏）
    /// 返回 request_repaint_after 的时长（.13 空闲节奏核对的依据）
    /// A008 #19：Tick 未到的兜底值改读 token（原 unwrap_or(100) 与 clock_tick_ms
    /// 同值双源——token 变更即漂移）
    pub fn next_repaint_interval(&self) -> std::time::Duration {
        let tick = self
            .time
            .as_ref()
            .map(|t| t.tick_ms.max(1) as u64)
            .unwrap_or_else(|| {
                accel_core::static_config::Static::get()
                    .base_i64("clock_tick_ms")
                    .max(1) as u64
            });
        std::time::Duration::from_millis(tick.min(1000))
    }
}

/// 平台副作用（A005 #22②：从 UI 帧线程移出——drain 只入队，工作线程执行）
#[derive(Debug, Clone)]
pub enum SideEffect {
    /// 闹钟触发通知（label, HH:MM）
    NotifyAlarm(String, String),
    /// 配置保存失败通知（PL016.07 分层：系统级驻留提醒；应用内另有 toast 即时反馈）
    NotifySaveFailed,
    /// 铃声（sound_type, sound_value）
    PlaySound(String, String),
}

/// 天气 toast 的城市显示名（PL038.18）：内置/自定义城市按当前语言取 name_en/name
fn weather_city_display(state: &UiState, city: &str) -> String {
    let entry =
        accel_core::world_search::by_name(city).or_else(|| state.world_custom_cities.get(city));
    let Some(entry) = entry else {
        return city.to_string();
    };
    match accel_core::i18n::language() {
        accel_core::types::Language::ZhCn => entry.name.clone(),
        accel_core::types::Language::EnUs => {
            if entry.name_en.trim().is_empty() {
                entry.name.clone()
            } else {
                entry.name_en.clone()
            }
        }
    }
}

/// 应用内 toast（PL016.07，审核 #8）：出生时刻驱动出入场动画——
/// 入场 0.3s 右侧滑入、驻留 TOAST_TTL、末 0.15s 滑出；当前仅错误红缘
/// （FIX013.19：Info toast 无生产者已删）
#[derive(Debug, Clone)]
pub struct Toast {
    pub title: String,
    pub body: String,
    pub born: std::time::Instant,
}

impl Toast {
    /// 错误 toast 构造（标题 + 正文）
    pub fn error(title: &str, body: &str) -> Toast {
        Toast {
            title: title.to_string(),
            body: body.to_string(),
            born: std::time::Instant::now(),
        }
    }
}

/// toast 驻留时长（含末段滑出；ui.json motion.toast_ttl_ms 单源）
pub fn toast_ttl() -> std::time::Duration {
    std::time::Duration::from_millis(crate::theme::motion_ms("toast_ttl_ms").max(200.0) as u64)
}

/// 副作用工作线程（A005 #22②）：std mpsc 无界队列（入队恒成功，UI 帧不阻塞）
/// 可注入 handler 便于单测（生产注入平台实现）
/// FIX007.13：线程创建失败记 error 留痕（原 .ok() 静默——线程缺席时通知与铃声
/// 全部缺席，仅靠 send 侧失败日志信息不足）
fn spawn_side_effect_worker<F>(rx: std::sync::mpsc::Receiver<SideEffect>, handler: F)
where
    F: Fn(SideEffect) + Send + 'static,
{
    if let Err(e) = std::thread::Builder::new()
        .name("accel-side-effects".into())
        .spawn(move || {
            while let Ok(effect) = rx.recv() {
                handler(effect);
            }
        })
    {
        tracing::error!("副作用工作线程创建失败（通知与铃声将缺席）: {e}");
    }
}

/// 生产副作用执行（通知 + 铃声；两者失败皆降级不阻塞）
fn apply_side_effect(effect: SideEffect) {
    match effect {
        SideEffect::NotifyAlarm(label, time) => {
            crate::platform::notify::notify_alarm(&label, &time);
        }
        SideEffect::NotifySaveFailed => {
            crate::platform::notify::notify_save_failed();
        }
        SideEffect::PlaySound(kind, value) => play_alarm_sound(&kind, &value),
    }
}

/// 命令出口（A005 #22①：通道满时不丢命令——入待发队列，下一帧 flush 重试）
struct CmdQueue {
    tx: Sender<FrontendCommand>,
    pending: std::cell::RefCell<std::collections::VecDeque<FrontendCommand>>,
}

// 待发队列上限（防后端长时间停摆导致无界增长；超限丢弃并记 error）
const PENDING_CAP: usize = 256;

impl CmdQueue {
    /// 建立待发队列（通道 + pending 上限；命令统一经 push/flush）
    fn new(tx: Sender<FrontendCommand>) -> CmdQueue {
        CmdQueue {
            tx,
            pending: std::cell::RefCell::new(std::collections::VecDeque::new()),
        }
    }

    /// 尝试直发；满则入待发队列（返回是否已直发）
    fn push(&self, cmd: FrontendCommand) -> bool {
        match self.tx.try_send(cmd) {
            Ok(()) => true,
            Err(tokio::sync::mpsc::error::TrySendError::Full(cmd)) => {
                let mut q = self.pending.borrow_mut();
                if q.len() >= PENDING_CAP {
                    tracing::error!("命令待发队列已满（{PENDING_CAP}），丢弃命令");
                } else {
                    q.push_back(cmd);
                }
                false
            }
            Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
                tracing::error!("命令通道已关闭，丢弃命令");
                false
            }
        }
    }

    /// 每帧 flush：按顺序补发待发命令，遇到再次满载即停（保序）
    fn flush(&self) {
        loop {
            let Some(cmd) = self.pending.borrow_mut().pop_front() else {
                return;
            };
            match self.tx.try_send(cmd) {
                Ok(()) => continue,
                Err(tokio::sync::mpsc::error::TrySendError::Full(cmd)) => {
                    self.pending.borrow_mut().push_front(cmd);
                    return;
                }
                Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
                    tracing::error!("命令通道已关闭，清空待发队列");
                    self.pending.borrow_mut().clear();
                    return;
                }
            }
        }
    }
}

/// 信号总线：AppHandle 持有（命令发送 + 事件接收 + 后端接口 + 副作用出队）
pub struct Bus {
    pub iface: Arc<AppInterface>,
    cmd: CmdQueue,
    evt_rx: Receiver<BackendEvent>,
    /// 平台副作用出口（通知/铃声由工作线程执行——A005 #22②）
    side_tx: std::sync::mpsc::Sender<SideEffect>,
}

impl Bus {
    /// 经 interface spawn 建立双通道 + 副作用工作线程（要求 tokio 上下文——
    /// eframe 装配期经共享 runtime block_on 进入；window::run 调用）
    pub fn spawn_on(iface: Arc<AppInterface>, runtime: &tokio::runtime::Runtime) -> Bus {
        Self::spawn_on_with(iface, runtime, apply_side_effect)
    }

    /// 注入副作用 handler 的构造（单测用：handler 可替换为收集闭包）
    pub fn spawn_on_with<F>(
        iface: Arc<AppInterface>,
        runtime: &tokio::runtime::Runtime,
        handler: F,
    ) -> Bus
    where
        F: Fn(SideEffect) + Send + 'static,
    {
        let (cmd_tx, evt_rx) = runtime.block_on(async { AppInterface::spawn(Arc::clone(&iface)) });
        let (side_tx, side_rx) = std::sync::mpsc::channel();
        spawn_side_effect_worker(side_rx, handler);
        Bus {
            iface,
            cmd: CmdQueue::new(cmd_tx),
            evt_rx,
            side_tx,
        }
    }

    /// 命令统一出口（页/控件发意图的唯一入口；A005 #22① 满通道入待发队列不丢）
    pub fn send(&self, cmd: FrontendCommand) {
        self.cmd.push(cmd);
    }

    /// 平台副作用的传输出口（A005 #22②：UI 帧线程只入队，工作线程执行）
    fn side_effect(&self, effect: SideEffect) {
        if self.side_tx.send(effect).is_err() {
            tracing::error!("副作用工作线程已退出，丢弃副作用事件");
        }
    }

    /// 每帧 drain：先补发待发命令 → while try_recv 消费全部积压事件 → UiState::apply
    /// ConfigSaved 后重拉倒计时目标同步快照（iface 拉取式通道）
    /// 闹钟触发/保存失败的平台通知与铃声经副作用线程（A005 #22②）
    /// FIX007.11：删除返回值（原「帧计数/节奏探针用」口径失实——唯一调用方
    /// window::logic 直接丢弃；帧计数由 AppHandle.repaint_count 承接）
    pub fn drain(&mut self, state: &mut UiState) {
        self.cmd.flush();
        // PL016.07：过期 toast 修剪（绘制层按 born 驱动动画，队列只留存活项）
        let ttl = toast_ttl();
        state.toasts.retain(|t| t.born.elapsed() < ttl);
        let mut need_reload = false;
        let mut need_rate_resync = false;
        loop {
            // FIX018.10：区分 Empty 与 Disconnected，core 异常退出不再静默冻结
            let evt = match self.evt_rx.try_recv() {
                Ok(evt) => evt,
                Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
                Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                    tracing::warn!("后端事件通道已断开，UI 停止接收 Tick/闹钟/天气事件");
                    break;
                }
            };
            match &evt {
                BackendEvent::AlarmTriggered(alarm) => {
                    // 系统通知 + 铃声经工作线程（失败皆降级不阻塞；触发事实已由
                    // AlarmsChanged/列表状态承载）；PL016.06 large 动效：表盘脉冲起点
                    self.side_effect(SideEffect::NotifyAlarm(
                        crate::i18n::alarm_label(&alarm.label),
                        alarm.time.clone(),
                    ));
                    self.side_effect(SideEffect::PlaySound(
                        alarm.sound_type.clone(),
                        alarm.sound_value.clone(),
                    ));
                }
                // PL033：快速闹钟到点——复用默认铃声与系统通知；事件已由 apply
                // 清空目标，Hero 随即恢复空态。通知时间用计划目标而非当前时刻。
                BackendEvent::QuickAlarmTriggered { target } => {
                    self.side_effect(SideEffect::PlaySound(
                        accel_core::alarm::default_sound_type(),
                        accel_core::alarm::default_sound_value(),
                    ));
                    self.side_effect(SideEffect::NotifyAlarm(
                        t(Keys::AlarmHeroLabel).to_string(),
                        target.format("%H:%M").to_string(),
                    ));
                }
                // PL034：启动补提醒——每张错过的卡一次通知与铃声；
                // 单次卡已由后端删除，循环卡保留
                BackendEvent::MissedAlarms(list) => {
                    for alarm in list {
                        self.side_effect(SideEffect::NotifyAlarm(
                            crate::i18n::alarm_label(&alarm.label),
                            alarm.time.clone(),
                        ));
                        self.side_effect(SideEffect::PlaySound(
                            alarm.sound_type.clone(),
                            alarm.sound_value.clone(),
                        ));
                    }
                }
                // FIX010.1 + FIX011.01：ConfigSaved(false) 已收敛为纯 IO 失败信号
                // （core 侧全部命令的拒绝路径均不回推 false——A011 #1 补齐世界/
                // 倒计时/几何六配置命令后全局成立）——此处「保存失败」只对真落盘
                // 失败触发；PL016.07 分层：应用内 toast 即时反馈 + 系统通知驻留兜底
                BackendEvent::ConfigSaved(false) => {
                    state.toasts.push(Toast::error(
                        t(Keys::ToastSaveFailedTitle),
                        t(Keys::ToastSaveFailedBody),
                    ));
                    self.side_effect(SideEffect::NotifySaveFailed);
                }
                // PL038：语言切换成功即刻生效（落在 prefs，也同步全局词条语言）
                BackendEvent::LanguageChanged {
                    language, saved, ..
                } => {
                    if *saved {
                        crate::i18n::set_language(*language);
                    } else {
                        state.toasts.push(Toast::error(
                            t(Keys::ToastSaveFailedTitle),
                            t(Keys::ToastSaveFailedBody),
                        ));
                    }
                }
                // PL016.03/07（审核 #2/#8）：天气失败应用内 toast（页面另有角标与
                // 旧值并存；不打系统通知防连刷骚扰）
                BackendEvent::WeatherFailed { city, reason } => {
                    // FIX013.09：只对当前 hero 弹 toast；旧城重试链失败仅留日志
                    if state.is_current_weather_city(city) {
                        let display_city = weather_city_display(state, city);
                        state.toasts.push(Toast::error(
                            &crate::i18n::fill(
                                t(Keys::ToastWeatherFailed),
                                &[("city", &display_city)],
                            ),
                            crate::i18n::error_text(reason),
                        ));
                    } else {
                        tracing::info!(
                            "非当前天气城市的失败事件，不弹 toast: {city}（{reason:?}）"
                        );
                    }
                }
                // A005 #19：倍率被拒 → 回拉权威值（乐观更新回退）
                BackendEvent::RateRejected(_) => need_rate_resync = true,
                _ => {}
            }
            if matches!(evt, BackendEvent::ConfigSaved(_)) {
                need_reload = true;
            }
            state.apply(evt);
        }
        if need_reload {
            state.countdown_targets = self.iface.get_countdown_targets();
            state.world_pins = self.iface.get_world_pins();
            let prefs = self.iface.get_ui_preferences();
            state.world_hero_city = prefs.world_hero_city.clone();
            // FIX014.7：只有读取成功才覆盖；失败保留旧快照，避免自定义城市被空集合清掉
            if let Some(custom) = self.iface.get_world_custom_cities() {
                state.world_custom_cities =
                    custom.into_iter().map(|e| (e.name.clone(), e)).collect();
            }
            // PL029：last_city 是 hero 的持久化镜像，ConfigSaved 后重拉同步
            state.prefs.last_city = prefs.last_city;
            // PATCH001：代理保存回执——成功同步归一化值，失败回滚到后端事实
            state.prefs.weather_use_proxy = prefs.weather_use_proxy;
            state.prefs.weather_proxy = prefs.weather_proxy.clone();
            // FIX014.14：不回写 proxy_draft——打开设置时已初始化，任意 ConfigSaved
            //（闹钟/倍率/几何）不得覆盖用户正在输入的代理地址
        }
        if need_rate_resync {
            state.rate = self.iface.get_rate();
        }
        // FIX014.13：添加草稿只在后端列表出现同 time+label 后清空；
        // 后端拒绝时列表不变，草稿保留，不误报成功
        if let Some((label, time)) = state.alarm_pending_add.clone()
            && state
                .alarms
                .iter()
                .any(|a| a.label == label && a.time == time)
        {
            state.alarm_draft_label.clear();
            state.alarm_draft_time.clear();
            state.alarm_pending_add = None;
        }
    }

    // 启动期偏好快照（A005 #15：生产零调用已删除——装配期用 `iface.get_ui_preferences()`）
    // FIX006.2：原 cmd_tx()（裸 Sender 出口，绕过 CmdQueue 待发队列）已删除——页面统一经 bus.send
}

/// 闹钟铃声分发（Python play_preset_sound/play_custom_sound 分支对等）：
/// preset → core::audio::play_preset（枚举反解）；custom → play_file（路径直放）
/// 其余 sound_type 回退 preset（alarm.rs 解析层已过滤，此处兜底同语义）
/// A005 #24：custom 路径加扩展名白名单校验（用户配置属外部输入，非法回退 preset）
fn play_alarm_sound(sound_type: &str, sound_value: &str) {
    if sound_type == "custom" && is_allowed_audio_path(sound_value) {
        accel_core::audio::play_file(std::path::Path::new(sound_value));
    } else {
        if sound_type == "custom" {
            tracing::warn!("自定义铃声路径非法（白名单外扩展名），回退预设: {sound_value}");
        }
        accel_core::audio::play_preset(accel_core::alarm::PresetSound::from_value(sound_value));
    }
}

/// 自定义铃声路径白名单（A005 #24：wav/mp3 扩展名 + 非空路径）
fn is_allowed_audio_path(value: &str) -> bool {
    let p = std::path::Path::new(value);
    p.is_absolute()
        && p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("wav") || e.eq_ignore_ascii_case("mp3"))
            .unwrap_or(false)
}

// ===== src/bus.rs 说明区 =====
// 输入：BackendEvent 流（后端事实）+ 页/控件命令意图 + AppInterface；
//   输出：UiState 快照 + 命令出口 + 副作用线程
// 逻辑步骤：drain 每帧「先 flush 待发命令 → while try_recv 消费事件 → apply 逐变体更新」
//   → 渲染层只读 state
// 设计理由：z.plan 修订一信号接口的 app 半边——UI 不直碰业务状态（页/控件只拿
//   &UiState 与命令出口）；锁不跨帧（drain 在 logic 首行完成）；Tick 节奏由后端推，
//   app 侧 next_repaint_interval 只做「取小 + 1s 兜底」
// A005 #22 修正：①命令出口满载时入待发队列（下一帧保序补发，帧路径零丢失，上限
//   PENDING_CAP）；②平台副作用（通知/铃声）经 std::thread 工作线程执行——UI 帧只入队，
//   不在渲染线程做 IO（入队恒成功，无界通道）
// 异常处理：send 满载入队/关闭记 error 不 panic；副作用线程退出时记 error 丢弃事件
// 关联依赖：accel-core::interface/types；消费方：window.rs AppHandle
#[cfg(test)]
mod tests {
    use super::*;
    use accel_core::types::TimeInfo;

    fn tick_info(tick_ms: i64) -> TimeInfo {
        TimeInfo {
            standard_datetime: "2026-10-16 12:00:00".into(),
            custom_time: "1:00:00".into(),
            chinese_date: String::new(),
            lunar_info: String::new(),
            lunar_parts: Default::default(),
            lunar_shichen: String::new(),
            lunar_yi: Vec::new(),
            lunar_ji: Vec::new(),
            lunar_jieqi: String::new(),
            lunar_festival: String::new(),
            dilation_percentage: 200.0,
            expanded_hours_per_day: 48.0,
            remaining_hours: 24.0,
            day_hours: 48,
            tick_ms,
        }
    }

    #[test]
    fn proxy_draft_initializes_from_prefs() {
        // PATCH001：草稿从后端事实初始化，dirty 初值 false
        let mut prefs = UiState::default().prefs;
        prefs.weather_use_proxy = true;
        prefs.weather_proxy = "http://127.0.0.1:10808".into();
        let draft = ProxyDraft::from_prefs(&prefs);
        assert!(draft.enabled);
        assert_eq!(draft.server, "http://127.0.0.1:10808");
        assert!(!draft.dirty);
    }

    #[test]
    fn weather_city_filter_uses_hero_then_last_city() {
        // FIX013.09：hero 非空时只认 hero；空 hero 回退 last_city
        let mut prefs = UiState::default().prefs;
        prefs.last_city = "上海".into();
        let mut state = UiState {
            world_hero_city: "北京".into(),
            prefs,
            ..UiState::default()
        };
        assert_eq!(state.current_weather_city(), "北京");
        assert!(state.is_current_weather_city("北京"));
        assert!(!state.is_current_weather_city("上海"));
        state.world_hero_city.clear();
        assert_eq!(state.current_weather_city(), "上海");
        assert!(state.is_current_weather_city("上海"));
    }

    #[test]
    fn apply_updates_snapshot() {
        // fake 事件驱动快照：Tick/RateChanged/Weather/Alarm 四变体
        let mut state = UiState::default();
        assert!(state.time.is_none());
        state.apply(BackendEvent::Tick(tick_info(50)));
        assert_eq!(state.time.as_ref().expect("应有快照").tick_ms, 50);
        state.apply(BackendEvent::RateChanged(5.5));
        assert_eq!(state.rate, 5.5);
        state.apply(BackendEvent::WeatherFailed {
            city: "北京".into(),
            reason: ErrorCode::NetworkUnavailable,
        });
        assert!(state.weather_errors.contains_key("北京"));
        let wd = accel_core::types::WeatherData {
            temperature: 20.0,
            humidity: 50.0,
            wind_speed: 5.0,
            apparent_temperature: 19.0,
            weather_code: 0,
            weather: "晴".into(),
            description: "晴".into(),
            icon: "☀".into(),
            hourly: Vec::new(),
            daily: Vec::new(),
        };
        state.apply(BackendEvent::WeatherUpdated {
            city: "北京".into(),
            data: wd,
        });
        assert!(state.weather.contains_key("北京"));
        assert!(
            !state.weather_errors.contains_key("北京"),
            "成功后失败态应清除"
        );
        state.apply(BackendEvent::AlarmsChanged(vec![]));
        assert!(state.alarms.is_empty());
        // PL016.03 回归（审核 #2，替代 A005 #13 旧口径）：失败事件保留同城旧数据
        // ——磁盘缓存回退语义，错误角标与数据并存（旧实现清数据致断网整页空白）
        state.apply(BackendEvent::WeatherFailed {
            city: "北京".into(),
            reason: ErrorCode::Unknown,
        });
        assert!(
            state.weather.contains_key("北京"),
            "失败后同城旧数据应保留（陈旧缓存回退）"
        );
        assert!(state.weather_errors.contains_key("北京"));
    }

    #[test]
    fn repaint_interval_bounds() {
        // 节奏取小：高速 tick 50ms 即用 50；低速 tick 钳 1s 兜底
        let mut state = UiState::default();
        assert_eq!(
            state.next_repaint_interval(),
            std::time::Duration::from_millis(100)
        );
        state.apply(BackendEvent::Tick(tick_info(50)));
        assert_eq!(
            state.next_repaint_interval(),
            std::time::Duration::from_millis(50)
        );
        state.apply(BackendEvent::Tick(tick_info(5000)));
        assert_eq!(
            state.next_repaint_interval(),
            std::time::Duration::from_millis(1000)
        );
    }

    #[test]
    fn language_changed_updates_prefs() {
        // PL038：回执只改快照；UI 侧生效由 window::sync_language 承担
        let mut state = UiState::default();
        state.prefs.language = accel_core::types::Language::EnUs;
        state.apply(BackendEvent::LanguageChanged {
            mode: accel_core::types::LanguageMode::ZhCn,
            language: accel_core::types::Language::ZhCn,
            saved: true,
        });
        assert_eq!(state.prefs.language, accel_core::types::Language::ZhCn);
        assert_eq!(
            state.prefs.language_mode,
            accel_core::types::LanguageMode::ZhCn
        );
    }

    #[test]
    fn quick_alarm_events_update_target() {
        // PL033：Started 写入目标，Triggered 清空（Hero 随回推恢复空态）
        let mut state = UiState::default();
        assert!(state.quick_alarm_target.is_none());
        let target = chrono::Local::now() + chrono::Duration::seconds(900);
        state.apply(BackendEvent::QuickAlarmStarted { target });
        assert_eq!(state.quick_alarm_target, Some(target));
        state.apply(BackendEvent::QuickAlarmTriggered { target });
        assert!(state.quick_alarm_target.is_none());
        state.apply(BackendEvent::QuickAlarmStarted { target });
        state.apply(BackendEvent::QuickAlarmCancelled);
        assert!(state.quick_alarm_target.is_none(), "重置不得留下目标");
    }

    #[cfg(windows)]
    #[test]
    fn custom_ringtone_path_whitelist() {
        // A005 #24 回归：仅 wav/mp3 绝对路径放行；其余（相对路径/其他扩展名/空）拒绝
        assert!(super::is_allowed_audio_path(r"C:\ring\a.mp3"));
        assert!(super::is_allowed_audio_path(r"C:\ring\b.WAV"));
        assert!(!super::is_allowed_audio_path("relative.mp3"));
        assert!(!super::is_allowed_audio_path(r"C:\ring\evil.exe"));
        assert!(!super::is_allowed_audio_path(""));
        assert!(!super::is_allowed_audio_path(r"C:\ring\noext"));
    }

    #[test]
    fn cmd_queue_never_loses_on_full() {
        // A005 #22① 回归：通道容量 1，连发 5 条命令——满载入待发队列，
        // flush 后按序全量到达（帧路径零丢失）
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("测试 runtime");
        let (_tx_keep, mut rx) = tokio::sync::mpsc::channel::<FrontendCommand>(1);
        let queue = CmdQueue::new(_tx_keep);
        for r in [1.0, 2.0, 3.0, 4.0, 5.0] {
            queue.push(FrontendCommand::SetRate(r));
        }
        let mut got = Vec::new();
        // 逐轮 flush + 消费（模拟后端节奏）
        for _ in 0..5 {
            queue.flush();
            if let Ok(FrontendCommand::SetRate(r)) = rx.try_recv() {
                got.push(r);
            }
        }
        rt.block_on(async {});
        assert_eq!(got, vec![1.0, 2.0, 3.0, 4.0, 5.0], "五条命令应保序零丢失");
    }

    #[test]
    fn side_effect_worker_delivers_off_thread() {
        // A005 #22② 回归：副作用经工作线程投递（UI 帧只入队）
        let (tx, rx) = std::sync::mpsc::channel::<SideEffect>();
        let sink = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let sink2 = std::sync::Arc::clone(&sink);
        spawn_side_effect_worker(rx, move |effect| {
            let tag = match effect {
                SideEffect::NotifyAlarm(l, t) => format!("alarm:{l}:{t}"),
                SideEffect::NotifySaveFailed => "save_failed".to_string(),
                SideEffect::PlaySound(k, v) => format!("sound:{k}:{v}"),
            };
            sink2.lock().expect("锁").push(tag);
        });
        tx.send(SideEffect::NotifyAlarm("起床".into(), "07:30".into()))
            .expect("发送");
        tx.send(SideEffect::PlaySound("preset".into(), "classic".into()))
            .expect("发送");
        // 等待工作线程消费（有界轮询）
        for _ in 0..50 {
            if sink.lock().expect("锁").len() == 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let got = sink.lock().expect("锁").clone();
        assert_eq!(
            got,
            vec![
                "alarm:起床:07:30".to_string(),
                "sound:preset:classic".to_string()
            ]
        );
    }

    #[test]
    fn repaint_fallback_reads_token() {
        // A008 #19 验收：Tick 未到的兜底间隔取 clock_tick_ms token（单源，钳 1ms）
        let state = UiState::default();
        let expected = accel_core::static_config::Static::get()
            .base_i64("clock_tick_ms")
            .max(1) as u64;
        assert_eq!(
            state.next_repaint_interval(),
            std::time::Duration::from_millis(expected.min(1000))
        );
    }

    #[test]
    fn save_now_done_keeps_request_id() {
        // FIX014.4：保存回执只记 ID，几何 ConfigSaved 不再改写
        let mut state = UiState::default();
        state.apply(BackendEvent::ConfigSaved(true));
        assert_eq!(state.save_now_done, None);
        state.apply(BackendEvent::SaveNowDone {
            request_id: 7,
            ok: true,
        });
        assert_eq!(state.save_now_done, Some(7));
        state.apply(BackendEvent::SaveNowDone {
            request_id: 0,
            ok: true,
        });
        assert_eq!(state.save_now_done, Some(7), "热键/调度回执不得覆盖退出 ID");
    }

    #[test]
    fn save_now_failure_does_not_ack_exit() {
        // FIX015.16：ok=false 不得写入退出回执，退出走 300ms 超时兜底
        let mut state = UiState::default();
        state.apply(BackendEvent::SaveNowDone {
            request_id: 9,
            ok: false,
        });
        assert_eq!(state.save_now_done, None);
    }
}
