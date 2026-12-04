//! 闹钟服务（modules/alarm_service.py 的 Rust 对等物）
//! 数据模型（serde 持久化兼容）/ 预设铃声枚举与参数表 / AlarmManager 状态机 /
//! Clock 抽象（可测性核心——杜绝真睡眠测试）

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, Timelike};
use serde::Serialize;
use serde_json::Value;

use crate::static_config::Static;

// ===== 预设铃声 =====

/// 预设铃声枚举（Python PresetSound 镜像）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PresetSound {
    Classic,
    Gentle,
    Beep,
    Chime,
}

impl PresetSound {
    /// 大小写不敏感匹配，未命中回退 CLASSIC（Python from_value 对等）
    pub fn from_value(value: &str) -> PresetSound {
        match value.to_lowercase().as_str() {
            "gentle" => PresetSound::Gentle,
            "beep" => PresetSound::Beep,
            "chime" => PresetSound::Chime,
            _ => PresetSound::Classic,
        }
    }
}

/// 预设铃播放参数（频率 Hz, 重复次数, 间隔毫秒）——Python _PRESET_SOUND_CONFIG 导出
pub const PRESET_SOUND_CONFIG: [(PresetSound, i64, i64, i64); 4] = [
    (PresetSound::Classic, 800, 3, 500),
    (PresetSound::Gentle, 600, 2, 800),
    (PresetSound::Beep, 1200, 5, 200),
    (PresetSound::Chime, 1000, 4, 600),
];

/// 每次蜂鸣持续时间（Python play_preset_sound 内字面量）
pub const PRESET_BEEP_DURATION_MS: u64 = 200;

// ===== 时钟抽象（可测性核心，杜绝真睡眠测试）=====

/// 时钟 trait：调度任务与触发判定经此注入（RealClock 生产 / VirtualClock 测试拨钟）
pub trait Clock: Send + Sync {
    /// 取当前本地时刻（调度轮询与触发判定的时间源）
    fn now(&self) -> DateTime<Local>;
}

/// 真实时钟（chrono Local）
pub struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> DateTime<Local> {
        Local::now()
    }
}

/// 虚拟时钟（测试可拨动；Arc 共享跨任务）
pub struct VirtualClock(pub std::sync::Arc<std::sync::Mutex<DateTime<Local>>>);

impl Clock for VirtualClock {
    fn now(&self) -> DateTime<Local> {
        *self.0.lock().expect("虚拟时钟锁中毒")
    }
}

// ===== 闹钟数据模型 =====

// 预设铃声类型标记（sound_type 字段取值——协议标识，与业务默认值分离）
const SOUND_TYPE_PRESET: &str = "preset";

/// 默认铃声类型（base.json `default_alarm_sound_type` token；FIX006.5：不再代码侧硬编码）
pub fn default_sound_type() -> String {
    crate::static_config::Static::get()
        .base_str("default_alarm_sound_type")
        .to_string()
}

/// 默认铃声取值（base.json `default_alarm_sound_value` token；FIX006.5：不再代码侧硬编码）
pub fn default_sound_value() -> String {
    crate::static_config::Static::get()
        .base_str("default_alarm_sound_value")
        .to_string()
}

/// 闹钟实体（Python Alarm.to_dict 字段名/默认值完全一致——持久化兼容硬约束）
/// FIX012.05：Deserialize derive 删除（零消费死代码——装载走手写 lenient
/// from_json_value，serde(default) 族属性随之移除；Serialize 经 to_json_value 活跃保留）
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Alarm {
    pub label: String,
    /// 触发时分（"HH:MM"）
    pub time: String,
    pub sound_type: String,
    pub sound_value: String,
    /// 重复星期（0-6 周一至周日，空 = 一次性）
    pub repeat_days: Vec<i64>,
    pub enabled: bool,
    pub id: String,
    pub created_at: String,
}

/// 新建闹钟草稿（AddAlarm 命令负载：无 id/created_at，落库时生成）
/// FIX012.05：Serialize/Deserialize derive 删除（零消费——总线进程内 mpsc 不经序列化）
#[derive(Debug, Clone, PartialEq)]
pub struct AlarmDraft {
    pub label: String,
    pub time: String,
    pub sound_type: String,
    pub sound_value: String,
    pub repeat_days: Vec<i64>,
    pub enabled: bool,
}

impl Alarm {
    /// 草稿落库（Python 构造路径对等）：生成 id/created_at + 规范化 + 时间校验
    /// 时间非法返回 None（Python 构造抛 ValueError 由调用方跳过的对等形态）；
    /// repeat_days 经 i64 域规范化（A009 #2：与装载路径 normalize_repeat_days
    /// 同防御——总线是协议边界，越界/重复日不落盘，防「每周静默不响」）
    pub fn from_draft(draft: AlarmDraft) -> Option<Alarm> {
        if parse_alarm_hhmm(&draft.time).is_none() {
            tracing::warn!("闹钟时间格式非法，拒绝创建: {:?}", draft.time);
            return None;
        }
        Some(Alarm {
            // FIX017.07/FIX018.05：空白标签回退“新闹钟”，时间保留原串
            label: normalize_alarm_label(&draft.label),
            time: draft.time,
            sound_type: draft.sound_type,
            sound_value: draft.sound_value,
            repeat_days: normalize_i64_days(&draft.repeat_days),
            enabled: draft.enabled,
            id: gen_id(),
            created_at: now_iso(),
        })
    }

    /// lenient 反序列化（Python from_dict tolerant 对等）：返回 None 表示整条拒绝
    /// created_at 键存在但非字符串 → 整条拒绝（FIX003.8 防一次性闹钟"复活"）；
    /// 其余字段类型过滤 + 默认兜底 + 时间校验失败 → None
    pub fn from_json_value(data: &Value) -> Option<Alarm> {
        let obj = data.as_object()?;
        if let Some(ca) = obj.get("created_at").filter(|ca| !ca.is_string()) {
            tracing::warn!("闹钟 created_at 类型非法，整条跳过: {ca:?}");
            return None;
        }
        let label = normalize_alarm_label(obj.get("label").and_then(Value::as_str)?);
        let time = obj.get("time").and_then(Value::as_str)?.to_string();
        // sound_type Literal 两值之外一律回退 preset（Python 类型过滤语义）
        let sound_type = match obj.get("sound_type").and_then(Value::as_str) {
            Some(SOUND_TYPE_PRESET) | Some("custom") => {
                obj["sound_type"].as_str().unwrap().to_string()
            }
            _ => default_sound_type(),
        };
        let sound_value = obj
            .get("sound_value")
            .and_then(Value::as_str)
            .map(String::from)
            .unwrap_or_else(default_sound_value);
        let repeat_days_raw = match obj.get("repeat_days") {
            Some(Value::Array(arr)) => arr.clone(),
            _ => Vec::new(),
        };
        let enabled = obj.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let id = obj
            .get("id")
            .and_then(Value::as_str)
            .map(String::from)
            .unwrap_or_else(gen_id);
        let created_at = obj
            .get("created_at")
            .and_then(Value::as_str)
            .map(String::from)
            .unwrap_or_else(now_iso);
        if parse_alarm_hhmm(&time).is_none() {
            tracing::warn!("闹钟时间格式非法，跳过条目: {time:?}");
            return None;
        }
        Some(Alarm {
            label,
            time,
            sound_type,
            sound_value,
            repeat_days: normalize_repeat_days(&repeat_days_raw),
            enabled,
            id,
            created_at,
        })
    }

    /// 序列化（Python to_dict/asdict 对等）
    pub fn to_json_value(&self) -> Value {
        serde_json::to_value(self).expect("Alarm 序列化不可能失败")
    }

    /// 无重复天数即为一次性
    pub fn is_one_time(&self) -> bool {
        self.repeat_days.is_empty()
    }

    /// 一次性闹钟的计划触发时刻（A005 #1 修正：计划日 = created_at 当日或 +1 顺延）
    /// 输入：自身字段（time/created_at）；输出：Some(计划日 + 目标时分) / 数据异常 None
    pub fn scheduled_at(&self) -> Option<NaiveDateTime> {
        let (alarm_hour, alarm_minute) = parse_alarm_hhmm(&self.time)?;
        let created = parse_created_at(&self.created_at)?;
        let mut date: NaiveDate = created.date();
        if (alarm_hour, alarm_minute) <= (created.hour(), created.minute()) {
            // 创建时刻已到/过设定时分（同分钟视为已过，防创建后当分钟即响）
            date += Duration::days(1);
        }
        date.and_hms_opt(alarm_hour, alarm_minute, 0)
    }

    /// 装载期过期判定（A005 #1：判据为"计划触发时刻已过"，非"创建日早于今日"）
    /// 输入：判定基准时刻 now；输出：是否应自动禁用（纯函数——装载与单测共用）
    /// 语义：计划时刻未到（含当日尚未到点）一律不判过期；恰在计划分钟内由触发路径处理
    pub fn is_expired_at(&self, now: DateTime<Local>) -> bool {
        if !self.enabled || !self.is_one_time() {
            return false;
        }
        if self.should_trigger_on(now) {
            return false;
        }
        self.scheduled_at()
            .is_some_and(|planned| planned < now.naive_local())
    }

    /// 启动补提醒判定：上次运行后到当前分钟前，是否错过一次计划时刻
    /// 单次按 scheduled_at；循环只检查今天，命中选中星期即算一次（不跨日补）
    pub fn missed_since(&self, last_run: NaiveDateTime, now: DateTime<Local>) -> bool {
        let Some((hour, minute)) = parse_alarm_hhmm(&self.time) else {
            return false;
        };
        let Some(now_floor) = now
            .naive_local()
            .with_second(0)
            .and_then(|t| t.with_nanosecond(0))
        else {
            return false;
        };
        if last_run >= now_floor {
            return false;
        }
        if self.repeat_days.is_empty() {
            return self
                .scheduled_at()
                .is_some_and(|planned| planned > last_run && planned < now_floor);
        }
        let today = now_floor.date();
        if !self
            .repeat_days
            .contains(&(today.weekday().num_days_from_monday() as i64))
        {
            return false;
        }
        let Some(occurrence) = today.and_hms_opt(hour, minute, 0) else {
            return false;
        };
        occurrence > last_run && occurrence < now_floor
    }

    /// 触发判定状态机（Python should_trigger_on 逐行对齐）
    /// 顺序：enabled → 时分等值 → repeat_days 空? 一次性路径（计划触发时刻
    /// =created_at 计划日 + 目标时分，数据异常保守不触发）/ 星期命中
    pub fn should_trigger_on(&self, check_time: DateTime<Local>) -> bool {
        if !self.enabled {
            return false;
        }
        let Some((alarm_hour, alarm_minute)) = parse_alarm_hhmm(&self.time) else {
            // 构造期已校验，此处不可达（防御：视同不触发）
            return false;
        };
        if alarm_hour != check_time.hour() || alarm_minute != check_time.minute() {
            return false;
        }
        if self.repeat_days.is_empty() {
            // 一次性：计划日 = 创建日或 +1 顺延（FIX001.20）；数据异常保守不触发
            let Some(planned) = self.scheduled_at() else {
                // created_at 数据异常保守不触发（FIX001.8：防意外每天响）
                return false;
            };
            return check_time.naive_local().date() == planned.date();
        }
        // 重复闹钟：当前星期（周一=0）命中
        self.repeat_days
            .contains(&(check_time.weekday().num_days_from_monday() as i64))
    }
}

/// 触发去重键：日期 + 分钟（check 与建/改/启用预置共用，防格式漂移）
fn minute_key(t: DateTime<Local>) -> String {
    t.format("%Y-%m-%d %H:%M").to_string()
}

/// 建/改/启用后预置当前分钟：当分钟不响，下周同分钟键不同正常触发
fn arm_guard(last: &mut HashMap<String, String>, alarm: &Alarm, now: DateTime<Local>) {
    if alarm.enabled && alarm.should_trigger_on(now) {
        last.insert(alarm.id.clone(), minute_key(now));
    }
}

/// HH:MM / HH:MM:SS 归一化解析（Python _parse_alarm_hhmm 对等：无冒号补 :00）
/// 实测 Python 语义：小时须两位（"9:30" 拒绝）、范围 0-23/0-59、秒与微秒可选
pub fn parse_alarm_hhmm(t: &str) -> Option<(u32, u32)> {
    let s = if t.contains(':') {
        t.to_string()
    } else {
        format!("{t}:00")
    };
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let hour = two_digit_u32(parts[0])?;
    let minute = two_digit_u32(parts[1])?;
    if hour > 23 || minute > 59 {
        return None;
    }
    if let Some(sec_part) = parts.get(2) {
        // 秒段：SS 或 SS.ffffff（仅校验形态，不参与触发比较）
        let (sec, frac) = match sec_part.split_once('.') {
            Some((s2, f)) => (s2, Some(f)),
            None => (*sec_part, None),
        };
        let sec = two_digit_u32(sec)?;
        if sec > 59 {
            return None;
        }
        if frac
            .is_some_and(|f| f.is_empty() || f.len() > 6 || !f.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
    }
    Some((hour, minute))
}

/// 闹钟标签规范化（FIX018.05）：trim；空/纯空白回退“新闹钟”。
pub fn normalize_alarm_label(label: &str) -> String {
    let label = label.trim();
    if label.is_empty() {
        "新闹钟".to_string()
    } else {
        label.to_string()
    }
}

/// 闹钟判重键（FIX017.07）：时间按 HH:MM 归一、标签 trim；
/// 解析失败时退回原串比较，避免非法旧条目被误判为重复。
fn same_alarm_key(a: &Alarm, time: &str, label: &str) -> bool {
    let label = label.trim();
    match (parse_alarm_hhmm(&a.time), parse_alarm_hhmm(time)) {
        (Some(x), Some(y)) => x == y && a.label.trim() == label,
        _ => a.time == time && a.label.trim() == label,
    }
}

/// 恰两位数字 → u32（"09" → 9；"9"/"009" → None——对齐 fromisoformat 严格位宽）
fn two_digit_u32(s: &str) -> Option<u32> {
    if s.len() != 2 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// created_at ISO 串解析（Python datetime.fromisoformat 对等：naive 本地形态为主，
/// 兼容 RFC3339 带偏移；失败返回 None）
fn parse_created_at(text: &str) -> Option<NaiveDateTime> {
    if let Ok(n) = NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S%.f") {
        return Some(n);
    }
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|d| d.naive_local())
}

/// i64 日域规范化（A009 #2 单源）：越界 [0,6] 剔除 / 去重保序——from_draft 直入
/// 路径与 normalize_repeat_days（Value 层宽容转换后）共用同一防御
fn normalize_i64_days(days: &[i64]) -> Vec<i64> {
    let mut normalized: Vec<i64> = Vec::new();
    for &day_int in days {
        if (0..=6).contains(&day_int) && !normalized.contains(&day_int) {
            normalized.push(day_int);
        }
    }
    normalized
}

/// repeat_days 规范化（Python __post_init__ 对等）：
/// 布尔剔除（int(True)=1 穿透防御）/ 非整数浮点剔除 / 字符串强转失败剔除 /
/// 越界 [0,6] 剔除 / 去重保序（i64 域规范化委托 normalize_i64_days 单源）
fn normalize_repeat_days(days: &[Value]) -> Vec<i64> {
    let parsed: Vec<i64> = days
        .iter()
        .filter_map(|day| match day {
            Value::Bool(_) => None,
            Value::Number(n) => match n.as_i64() {
                Some(i) => Some(i),
                None => {
                    let f = n.as_f64().expect("数值变体必可取 f64");
                    if f.fract() != 0.0 || f.abs() > 9_007_199_254_740_992.0 {
                        None
                    } else {
                        Some(f as i64)
                    }
                }
            },
            Value::String(s) => s.parse::<i64>().ok(),
            _ => None,
        })
        .collect();
    normalize_i64_days(&parsed)
}

// default_true 随 FIX012.05 serde(default) 属性移除删除（唯一消费面为该属性）

/// 生成闹钟 id（8 位十六进制，uuid4[:8] 形态对齐）
/// FIX007.1：原「pid^纳秒取高 32 位」实际只随纳秒 bit32..63 变化（粒度 2^32ns≈4.3s），
/// 同刻连发必碰撞；改为「计数高位 + 椒盐低位」，同进程计数互异即 id 互异
fn gen_id() -> String {
    static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let counter = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    gen_id_from(std::process::id(), nanos, counter)
}

/// id 拼装纯函数（可测核心）：高 4 位 = 计数低 16 位（同进程递增必异），低 4 位 =
/// pid^纳秒低位椒盐（跨进程/跨时刻区分）；仅「计数回绕 65536 次且椒盐同值」双重
/// 巧合才碰撞——纳秒钟连续走动下不可达
fn gen_id_from(pid: u32, nanos: u128, counter: u32) -> String {
    let count16 = counter & 0xFFFF;
    let seed16 = (pid ^ nanos as u32) & 0xFFFF;
    format!("{count16:04x}{seed16:04x}")
}

/// 创建时刻（Python datetime.now().isoformat() 形态对等：微秒为 0 省略小数段）
fn now_iso() -> String {
    iso_of(Local::now().naive_local())
}

/// 指定时刻的 ISO 串（toggle 重排用注入 now，保证测试确定性）
fn iso_of(now: chrono::NaiveDateTime) -> String {
    if now.nanosecond() == 0 {
        now.format("%Y-%m-%dT%H:%M:%S").to_string()
    } else {
        now.format("%Y-%m-%dT%H:%M:%S%.6f").to_string()
    }
}

// ===== 闹钟管理器 =====

/// 闹钟管理器（Python AlarmManager 镜像）：上限 token / 同时间同标签去重 /
/// 同分钟触发去重（仅内存，FIX001.21 P3#15 豁免延续）
pub struct AlarmManager {
    /// 内部列表（A009 #12：pub(crate)——crate 外经 add/remove 等方法操作，
    /// 不绕过上限与去重防御）
    pub(crate) alarms: Vec<Alarm>,
    max_alarms: usize,
    /// alarm_id → "YYYY-MM-DD HH:MM"（含日期维度，跨天不误判，S8.1）
    last_triggered: HashMap<String, String>,
    /// 装载期被自动禁用的过期单次闹钟 id（启动补提醒可识别，手动禁用不在此列）
    pub(crate) expired_on_load: HashSet<String>,
}

impl AlarmManager {
    /// 空列表启动；上限取 base.max_alarms token
    pub fn new() -> Self {
        AlarmManager {
            alarms: Vec::new(),
            max_alarms: Static::get().base_i64("max_alarms") as usize,
            last_triggered: HashMap::new(),
            expired_on_load: HashSet::new(),
        }
    }

    /// 添加：上限校验 + 同时间同标签去重（失败记日志返 false）
    /// FIX015.01：now 用于当分钟预置去重键，避免刚添加就立即触发
    pub fn add_alarm(&mut self, alarm: Alarm, now: DateTime<Local>) -> bool {
        if self.alarms.len() >= self.max_alarms {
            tracing::warn!("已达到最大闹钟数量限制 ({})", self.max_alarms);
            return false;
        }
        if self
            .alarms
            .iter()
            .any(|e| same_alarm_key(e, &alarm.time, &alarm.label))
        {
            tracing::warn!("已存在相同时间和标签的闹钟");
            return false;
        }
        self.alarms.push(alarm);
        let (alarms, last) = (&self.alarms, &mut self.last_triggered);
        arm_guard(last, &alarms[alarms.len() - 1], now);
        true
    }

    /// 删除：同时清理触发去重记录
    pub fn remove_alarm(&mut self, alarm_id: &str) -> bool {
        if let Some(pos) = self.alarms.iter().position(|a| a.id == alarm_id) {
            self.alarms.remove(pos);
            self.last_triggered.remove(alarm_id);
            self.expired_on_load.remove(alarm_id);
            return true;
        }
        false
    }

    /// 编辑替换：保留原 ID 原位替换；去重检查排除自身（FIX003.7）
    /// FIX010.7：入参防线——时间非法拒绝 + 重复日规范化（A009 #2 同形态复发预防，
    /// ReplaceAlarm 接线前兜底，与 from_draft 同一防御口径）
    /// 循环 -> 单次时刷新 created_at，使单次目标从当前时刻重新排期
    pub fn replace_alarm(&mut self, alarm: Alarm, now: DateTime<Local>) -> bool {
        if parse_alarm_hhmm(&alarm.time).is_none() {
            tracing::warn!("替换闹钟时间非法，拒绝: {:?}", alarm.time);
            return false;
        }
        let old_days = self
            .alarms
            .iter()
            .find(|e| e.id == alarm.id)
            .map(|e| e.repeat_days.clone());
        let mut alarm = alarm;
        alarm.repeat_days = normalize_i64_days(&alarm.repeat_days);
        if old_days.is_some_and(|days| !days.is_empty()) && alarm.repeat_days.is_empty() {
            alarm.created_at = iso_of(now.naive_local());
        }
        if self
            .alarms
            .iter()
            .any(|e| e.id != alarm.id && same_alarm_key(e, &alarm.time, &alarm.label))
        {
            tracing::warn!("已存在相同时间和标签的闹钟");
            return false;
        }
        if let Some(pos) = self.alarms.iter().position(|e| e.id == alarm.id) {
            self.alarms[pos] = alarm;
            self.expired_on_load.remove(&self.alarms[pos].id);
            // FIX015.01：编辑到当前分钟同样预置，避免替换后立即触发
            let (alarms, last) = (&self.alarms, &mut self.last_triggered);
            arm_guard(last, &alarms[pos], now);
            return true;
        }
        false
    }

    /// 启用/禁用翻转；过期一次性重新启用时刷新 created_at 重新排期（FIX013.22）
    /// 注意 is_expired_at 对 disabled 条目首行返回 false，这里直接按计划时刻判定
    pub fn toggle_alarm(&mut self, alarm_id: &str, now: DateTime<Local>) -> bool {
        if let Some(pos) = self.alarms.iter().position(|a| a.id == alarm_id) {
            {
                let alarm = &mut self.alarms[pos];
                if !alarm.enabled
                    && alarm.is_one_time()
                    && alarm
                        .scheduled_at()
                        .is_some_and(|planned| planned < now.naive_local())
                {
                    alarm.created_at = iso_of(now.naive_local());
                }
                alarm.enabled = !alarm.enabled;
            }
            self.expired_on_load.remove(alarm_id);
            // FIX015.01：启用方向在当前分钟预置；禁用方向 arm_guard 内 enabled=false 不写
            let (alarms, last) = (&self.alarms, &mut self.last_triggered);
            arm_guard(last, &alarms[pos], now);
            return true;
        }
        false
    }

    /// 取走 last_run 之后、当前分钟前错过的闹钟：单次从列表删除，循环保留
    /// 启动补提醒与运行中睡眠唤醒共用
    pub fn take_missed_since(
        &mut self,
        last_run: NaiveDateTime,
        now: DateTime<Local>,
    ) -> Vec<Alarm> {
        let mut missed = Vec::new();
        let mut remove_ids = Vec::new();
        for alarm in &self.alarms {
            let armed = alarm.enabled || self.expired_on_load.contains(&alarm.id);
            if armed && alarm.missed_since(last_run, now) {
                missed.push(alarm.clone());
                if alarm.is_one_time() {
                    remove_ids.push(alarm.id.clone());
                }
            }
        }
        for id in remove_ids {
            self.remove_alarm(&id);
        }
        missed
    }

    /// 触发检查（Python check_alarms 对等）：disabled 跳过 → 同分钟去重 →
    /// 状态机命中收集并记录去重键；返回命中克隆列表
    pub fn check_alarms(&mut self, check_time: DateTime<Local>) -> Vec<Alarm> {
        let time_str = minute_key(check_time);
        let mut triggered = Vec::new();
        for alarm in &self.alarms {
            if !alarm.enabled {
                continue;
            }
            if self.last_triggered.get(&alarm.id).map(String::as_str) == Some(time_str.as_str()) {
                continue;
            }
            if alarm.should_trigger_on(check_time) {
                triggered.push(alarm.clone());
                self.last_triggered
                    .insert(alarm.id.clone(), time_str.clone());
            }
        }
        triggered
    }

    /// 序列化列表（Python to_dict_list）
    pub fn to_value_list(&self) -> Vec<Value> {
        self.alarms.iter().map(Alarm::to_json_value).collect()
    }

    /// 装载（Python from_dict_list 对等）：空条目/解析失败过滤 + 超限截断 +
    /// 过期一次性自动禁用（FIX004.14/FIX004.15）；now 注入保证测试确定性
    pub fn from_value_list(&mut self, data: &[Value], now: DateTime<Local>) {
        let mut loaded: Vec<Alarm> = Vec::new();
        for item in data {
            // Python `if not item`：null 与空对象跳过（零告警）
            let is_empty = match item {
                Value::Null => true,
                Value::Object(o) => o.is_empty(),
                _ => false,
            };
            if is_empty {
                continue;
            }
            match Alarm::from_json_value(item) {
                Some(alarm) => loaded.push(alarm),
                None => tracing::warn!("跳过无法解析的闹钟条目: {item:?}"),
            }
        }
        if loaded.len() > self.max_alarms {
            tracing::warn!(
                "闹钟数量超限，已截断: {} → {}",
                loaded.len(),
                self.max_alarms
            );
            loaded.truncate(self.max_alarms);
        }
        // 过期一次性禁用：计划触发时刻已过（A005 #1 修正判据——原"创建日 < 今日"
        // 会误禁"昨日建、次日触发"的待触发条目，见 is_expired_at）
        self.expired_on_load.clear();
        for alarm in &mut loaded {
            if alarm.is_expired_at(now) {
                alarm.enabled = false;
                self.expired_on_load.insert(alarm.id.clone());
                let planned = alarm
                    .scheduled_at()
                    .map(|t| t.date().to_string())
                    .unwrap_or_default();
                tracing::warn!(
                    "一次性闹钟已过期（计划日 {planned}），自动禁用: {}",
                    alarm.label
                );
            }
        }
        self.alarms = loaded;
    }
}

impl Default for AlarmManager {
    fn default() -> Self {
        Self::new()
    }
}

// ===== src/alarm.rs 说明区 =====
// 输入：闹钟 JSON（lenient）/ 草稿 / 注入检查时刻；输出：实体/管理器操作结果/命中列表
// 逻辑步骤（状态机顺序即实现顺序，z.plan 修订二·E）：enabled → HH:MM 等值 →
//   repeat_days 空 ? 一次性（created_at 计划日 = 创建日或 +1 顺延 / 异常保守不触发）
//   : 星期命中；去重键 "YYYY-MM-DD HH:MM" 仅内存（豁免延续）
// 设计理由：字段名/默认值与 Python to_dict 逐字一致（持久化兼容）；created_at
//   特殊拒绝路径（键在非字符串）优先于类型过滤（FIX003.8 防复活）；时间解析
//   实测对齐 fromisoformat（两位小时严格位宽、"9:30" 拒绝、无冒号补 :00 后仍
//   须合法）；gen_id 8 位十六进制对齐 uuid4[:8] 形态（FIX007.1：计数高位+椒盐低位，
//   原 pid×纳秒 xor 取高 32 位存在 4.3s 粒度碰撞，实证探头 .temp/genid_probe_v2.rs）；
//   now_iso 微秒为 0 省略段
//   对齐 isoformat；Clock trait 注入使调度与触发全链可测（无真睡眠）
// 异常处理：lenient 装载全路径 None 跳过 + warning；管理器操作布尔返回；
//   parse_alarm_hhmm/parse_created_at 全 Option 无 panic
// 已知偏移（登记 z.plan）：①x.progress 任务文本「"9:30" 补 :00」与 Python 实测
//   不符（"9:30" 即拒绝——单 digit 小时非法），以 Python 为准；②gen_id 以
//   「自增计数+pid/纳秒椒盐」代替 uuid4（同 8 位形态，无 uuid 依赖；同进程
//   AtomicU32 计数互异保证 id 互异）；③**A005 #1 修复**：
//   装载期过期判据由「创建日 < 今日」改为「计划触发时刻已过」（is_expired_at +
//   scheduled_at 纯函数）——原判据会误禁"昨日建、次日触发"的待触发条目（Python
//   侧同源缺陷，`.archived/` 不回移）
// 关联配置：max_alarms（base.json token）；消费方：interface（PL012.07/.10）、
//   rodio 播放（PRESET_SOUND_CONFIG/PRESET_BEEP_DURATION_MS，PL012.08）
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn local(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Local> {
        let naive = NaiveDate::from_ymd_opt(y, m, d)
            .expect("日期合法")
            .and_hms_opt(h, mi, 0)
            .expect("时刻合法");
        Local.from_local_datetime(&naive).single().expect("无歧义")
    }

    fn find<'a>(m: &'a AlarmManager, id: &str) -> &'a Alarm {
        m.alarms
            .iter()
            .find(|a| a.id == id)
            .expect("测试条目应存在")
    }

    fn alarm_json(id: &str, label: &str, time: &str, repeat: Value, created: &str) -> Value {
        serde_json::json!({
            "label": label, "time": time, "repeat_days": repeat,
            "enabled": true, "id": id, "created_at": created,
            "sound_type": "preset", "sound_value": "classic",
        })
    }

    #[test]
    fn from_draft_normalizes_repeat_days() {
        // A009 #2 验收：总线草稿路径与装载路径同防御——越界/负值剔除、重复去重保序
        let draft = AlarmDraft {
            label: "norm".into(),
            time: "07:30".into(),
            sound_type: "preset".into(),
            sound_value: "classic".into(),
            repeat_days: vec![9, 2, 2, -1],
            enabled: true,
        };
        let alarm = Alarm::from_draft(draft).expect("合法草稿应创建");
        assert_eq!(alarm.repeat_days, vec![2], "越界剔除 + 去重保序");
        // 合法值原样保留
        let draft = AlarmDraft {
            label: "norm2".into(),
            time: "08:00".into(),
            sound_type: "preset".into(),
            sound_value: "classic".into(),
            repeat_days: vec![1, 3, 5],
            enabled: true,
        };
        let alarm = Alarm::from_draft(draft).expect("合法草稿应创建");
        assert_eq!(alarm.repeat_days, vec![1, 3, 5]);
    }

    #[test]
    fn preset_sound_enum_contract() {
        // 大小写匹配/未知回退；展示方法已随 FIX013.19 删除
        assert_eq!(PresetSound::from_value("GENTLE"), PresetSound::Gentle);
        assert_eq!(PresetSound::from_value("nope"), PresetSound::Classic);
        // 常量表逐条对 Python 值
        assert_eq!(PRESET_SOUND_CONFIG[0], (PresetSound::Classic, 800, 3, 500));
        assert_eq!(PRESET_SOUND_CONFIG[1], (PresetSound::Gentle, 600, 2, 800));
        assert_eq!(PRESET_SOUND_CONFIG[2], (PresetSound::Beep, 1200, 5, 200));
        assert_eq!(PRESET_SOUND_CONFIG[3], (PresetSound::Chime, 1000, 4, 600));
    }

    #[test]
    fn time_format_semantics() {
        // Python fromisoformat 实测语义（PL012.05 移植基线）
        assert_eq!(parse_alarm_hhmm("09:30"), Some((9, 30)));
        assert_eq!(parse_alarm_hhmm("09:30:45"), Some((9, 30)));
        assert_eq!(parse_alarm_hhmm("09:30:45.5"), Some((9, 30)));
        assert_eq!(parse_alarm_hhmm("9:30"), None, "单位数小时应拒绝");
        assert_eq!(parse_alarm_hhmm("25:00"), None);
        assert_eq!(parse_alarm_hhmm("09:60"), None);
        assert_eq!(parse_alarm_hhmm(""), None);
        // 无冒号补 :00 后仍须两位合法（"0930:00" 非法）
        assert_eq!(parse_alarm_hhmm("0930"), None);
    }

    #[test]
    fn repeat_days_normalization() {
        // 模型类用例移植（Python 实码语义：布尔剔除防 int(True)=1 穿透）：
        // [true]→[]、[1.7]/["1.5"]→[]、[9]→[]、字符串/整数/整值浮点收
        let n = |v: Value| normalize_repeat_days(v.as_array().unwrap());
        assert_eq!(n(serde_json::json!([true])), Vec::<i64>::new(), "布尔剔除");
        assert_eq!(n(serde_json::json!([1.7])), Vec::<i64>::new());
        assert_eq!(n(serde_json::json!(["1.5"])), Vec::<i64>::new());
        assert_eq!(n(serde_json::json!([9])), Vec::<i64>::new());
        assert_eq!(n(serde_json::json!(["2", 3, 4.0])), vec![2, 3, 4]);
        assert_eq!(n(serde_json::json!([1, "1", 1.0])), vec![1], "去重保序");
        assert_eq!(
            n(serde_json::json!([null, [1], {"a":1}])),
            Vec::<i64>::new()
        );
    }

    #[test]
    fn from_json_reject_paths() {
        // created_at 键在但非字符串 → 整条拒绝（FIX003.8）
        let mut v = alarm_json(
            "t1",
            "a",
            "09:30",
            serde_json::json!([]),
            "2026-01-01T08:00:00",
        );
        v["created_at"] = serde_json::json!(42);
        assert!(Alarm::from_json_value(&v).is_none());
        // 时间非法 → 拒绝
        let bad_time = alarm_json(
            "t1",
            "a",
            "25:00",
            serde_json::json!([]),
            "2026-01-01T08:00:00",
        );
        assert!(Alarm::from_json_value(&bad_time).is_none());
        // 缺 label → 拒绝（必填）
        let mut no_label = alarm_json(
            "t1",
            "a",
            "09:30",
            serde_json::json!([]),
            "2026-01-01T08:00:00",
        );
        no_label.as_object_mut().unwrap().remove("label");
        assert!(Alarm::from_json_value(&no_label).is_none());
        // sound_type 非法值回退 preset；repeat_days 混型规范化
        let mut dirty = alarm_json(
            "t1",
            "a",
            "09:30",
            serde_json::json!([true, 9]),
            "2026-01-01T08:00:00",
        );
        dirty["sound_type"] = serde_json::json!("weird");
        dirty["enabled"] = serde_json::json!("yes");
        let a = Alarm::from_json_value(&dirty).expect("应装载");
        assert_eq!(a.sound_type, "preset");
        assert!(a.enabled, "非布尔 enabled 过滤回退默认 true");
        assert_eq!(a.repeat_days, Vec::<i64>::new(), "true 剔除且 9 越界剔除");
        // created_at 缺失 → 默认生成（旧配置兼容）
        let mut no_ca = alarm_json(
            "t1",
            "a",
            "09:30",
            serde_json::json!([]),
            "2026-01-01T08:00:00",
        );
        no_ca.as_object_mut().unwrap().remove("created_at");
        let a2 = Alarm::from_json_value(&no_ca).expect("应装载");
        assert!(!a2.created_at.is_empty());
    }

    #[test]
    fn one_time_cross_day_postponement() {
        // 跨天顺延（FIX001.20）：23:50 建次日 08:00 → 计划日为次日
        let a = Alarm::from_json_value(&alarm_json(
            "o1",
            "早起",
            "08:00",
            serde_json::json!([]),
            "2026-06-01T23:50:00",
        ))
        .expect("装载");
        assert!(
            !a.should_trigger_on(local(2026, 6, 1, 8, 0)),
            "创建当日不应触发"
        );
        assert!(
            a.should_trigger_on(local(2026, 6, 2, 8, 0)),
            "顺延次日应触发"
        );
        assert!(
            !a.should_trigger_on(local(2026, 6, 3, 8, 0)),
            "第三日不再触发"
        );
        // 创建时刻未过设定时分 → 当日触发
        let b = Alarm::from_json_value(&alarm_json(
            "o2",
            "早起",
            "08:00",
            serde_json::json!([]),
            "2026-06-01T07:00:00",
        ))
        .expect("装载");
        assert!(b.should_trigger_on(local(2026, 6, 1, 8, 0)));
        // 同分钟视为已过（防创建后当分钟即响）
        let c = Alarm::from_json_value(&alarm_json(
            "o3",
            "早起",
            "08:00",
            serde_json::json!([]),
            "2026-06-01T08:00:00",
        ))
        .expect("装载");
        assert!(!c.should_trigger_on(local(2026, 6, 1, 8, 0)));
        assert!(c.should_trigger_on(local(2026, 6, 2, 8, 0)));
    }

    #[test]
    fn created_at_invalid_no_revive() {
        // created_at 非法串：保守不触发（FIX001.8 防复活），也不因解析 panic
        let mut v = alarm_json("t1", "a", "09:30", serde_json::json!([]), "not-a-date");
        v["created_at"] = serde_json::json!("not-a-date");
        let a = Alarm::from_json_value(&v).expect("字符串形态应装载");
        assert!(!a.should_trigger_on(local(2026, 6, 1, 9, 30)));
    }

    #[test]
    fn expiry_uses_planned_time_not_created_date() {
        // A005 #1 回归：昨日 23:50 建、目标今日 08:00 的待触发条目，在计划时刻
        // 到达前装载不得判过期（原判据 created.date() < today 会误禁 → 闹钟永不响）
        let a = Alarm::from_json_value(&alarm_json(
            "p1",
            "早起",
            "08:00",
            serde_json::json!([]),
            "2026-06-01T23:50:00",
        ))
        .expect("装载");
        assert_eq!(
            a.scheduled_at().map(|t| t.to_string()),
            Some("2026-06-02 08:00:00".to_string()),
            "计划触发时刻 = 创建日 +1 的 08:00"
        );
        assert!(
            !a.is_expired_at(local(2026, 6, 1, 23, 55)),
            "创建当日不得判过期"
        );
        assert!(
            !a.is_expired_at(local(2026, 6, 2, 6, 0)),
            "计划日尚未到点不得判过期（本次修正点）"
        );
        assert!(
            !a.is_expired_at(local(2026, 6, 2, 8, 0)),
            "计划分钟内不判过期（交由触发路径处理）"
        );
        assert!(
            a.is_expired_at(local(2026, 6, 2, 9, 0)),
            "计划时刻已过才判过期"
        );
        assert!(a.should_trigger_on(local(2026, 6, 2, 8, 0)), "计划时刻命中");
        assert!(!a.should_trigger_on(local(2026, 6, 2, 9, 0)));
    }

    #[test]
    fn repeat_weekday_hit() {
        // 重复闹钟按星期：2026-06-01 是周一（weekday 0）
        let a = Alarm::from_json_value(&alarm_json(
            "w1",
            "工作",
            "09:30",
            serde_json::json!([0, 2]),
            "2026-05-01T08:00:00",
        ))
        .expect("装载");
        assert!(a.should_trigger_on(local(2026, 6, 1, 9, 30)), "周一命中");
        assert!(!a.should_trigger_on(local(2026, 6, 2, 9, 30)), "周二不命中");
        assert!(a.should_trigger_on(local(2026, 6, 3, 9, 30)), "周三命中");
        assert!(
            !a.should_trigger_on(local(2026, 6, 1, 9, 31)),
            "时分不等不命中"
        );
    }

    #[test]
    fn manager_crud_and_dedup() {
        // 上限/同时间同标签去重/编辑排除自身/删除清去重/翻转
        let mut m = AlarmManager::new();
        assert_eq!(m.max_alarms, 10);
        let a1 = Alarm::from_json_value(&alarm_json(
            "id1",
            "a",
            "08:00",
            serde_json::json!([]),
            "2026-05-01T07:00:00",
        ))
        .unwrap();
        assert!(m.add_alarm(a1.clone(), local(2026, 5, 1, 7, 0)));
        let dup = Alarm::from_json_value(&alarm_json(
            "id2",
            "a",
            "08:00",
            serde_json::json!([]),
            "2026-05-02T07:00:00",
        ))
        .unwrap();
        assert!(
            !m.add_alarm(dup, local(2026, 5, 1, 7, 0)),
            "同时间同标签应拒绝"
        );
        // 编辑成重复拒且列表不变（FIX003.7：replace 去重排除自身）
        let mut edited = a1.clone();
        edited.label = "b".into();
        edited.time = "08:00".into();
        assert!(m.replace_alarm(edited, local(2026, 5, 2, 10, 0)));
        let other = Alarm::from_json_value(&alarm_json(
            "id3",
            "c",
            "09:00",
            serde_json::json!([1]),
            "2026-05-01T07:00:00",
        ))
        .unwrap();
        assert!(m.add_alarm(other.clone(), local(2026, 5, 1, 7, 0)));
        // 重复编辑目标（改成与 other 同时间同标签）应拒绝
        let mut clash = find(&m, &a1.id).clone();
        clash.label = "c".into();
        clash.time = "09:00".into();
        assert!(
            !m.replace_alarm(clash, local(2026, 5, 2, 10, 0)),
            "编辑成重复条目应拒绝"
        );
        assert_eq!(m.alarms.len(), 2);
        // toggle
        assert!(m.toggle_alarm(&other.id, local(2026, 5, 2, 10, 0)));
        assert!(!find(&m, &other.id).enabled);
        // remove 清去重键
        assert!(m.remove_alarm(&other.id));
        assert!(!m.remove_alarm(&other.id));
        assert_eq!(m.alarms.len(), 1);
    }

    #[test]
    fn dedup_trims_label_and_normalizes_seconds() {
        // FIX017.07：首尾空白与 HH:MM:SS 旧档不得绕过同分钟判重
        let mut m = AlarmManager::new();
        let base = Alarm::from_draft(AlarmDraft {
            label: "起床".into(),
            time: "07:30".into(),
            sound_type: "preset".into(),
            sound_value: "classic".into(),
            repeat_days: vec![],
            enabled: true,
        })
        .expect("合法草稿");
        assert!(m.add_alarm(base, local(2026, 5, 1, 7, 0)));
        let spaced = Alarm::from_draft(AlarmDraft {
            label: " 起床 ".into(),
            time: "07:30".into(),
            sound_type: "preset".into(),
            sound_value: "classic".into(),
            repeat_days: vec![],
            enabled: true,
        })
        .expect("合法草稿");
        assert!(!m.add_alarm(spaced, local(2026, 5, 1, 7, 0)));
        let legacy = Alarm::from_json_value(&alarm_json(
            "legacy",
            "起床",
            "07:30:00",
            serde_json::json!([]),
            "2026-05-01T07:00:00",
        ))
        .expect("旧档条目");
        assert!(!m.add_alarm(legacy, local(2026, 5, 1, 7, 0)));
    }

    #[test]
    fn empty_label_falls_back_to_default() {
        // FIX018.05：空/纯空白标签回退“新闹钟”，草稿与旧档同口径
        let draft = Alarm::from_draft(AlarmDraft {
            label: "   ".into(),
            time: "07:30".into(),
            sound_type: "preset".into(),
            sound_value: "classic".into(),
            repeat_days: vec![],
            enabled: true,
        })
        .expect("合法草稿");
        assert_eq!(draft.label, "新闹钟");
        let legacy = Alarm::from_json_value(&alarm_json(
            "legacy-empty",
            "   ",
            "07:30",
            serde_json::json!([]),
            "2026-05-01T07:00:00",
        ))
        .expect("旧档条目");
        assert_eq!(legacy.label, "新闹钟");
    }

    #[test]
    fn replace_alarm_rejects_bad_time_and_normalizes_days() {
        // FIX010.7 验收：ReplaceAlarm 接线前防线——非法时间拒绝原条目不动；
        // 越界/重复日在入表前规范化（A009 #2 同形态复发预防）
        let mut m = AlarmManager::new();
        let base = Alarm::from_json_value(&alarm_json(
            "r1",
            "x",
            "08:00",
            serde_json::json!([]),
            "2026-05-01T07:00:00",
        ))
        .unwrap();
        assert!(m.add_alarm(base, local(2026, 5, 1, 7, 0)));
        let mut bad = find(&m, "r1").clone();
        bad.time = "9:30".into();
        assert!(
            !m.replace_alarm(bad, local(2026, 5, 1, 7, 0)),
            "非法时间应拒绝"
        );
        assert_eq!(find(&m, "r1").time, "08:00", "原条目不动");
        let mut dirty = find(&m, "r1").clone();
        dirty.repeat_days = vec![9, 2, 2, -1];
        assert!(
            m.replace_alarm(dirty, local(2026, 5, 1, 7, 0)),
            "日域可规范化应放行"
        );
        assert_eq!(find(&m, "r1").repeat_days, vec![2], "越界剔除 + 去重保序");
        // 循环 -> 单次刷新 created_at，单次目标从当前时刻重新排期
        let mut weekly = find(&m, "r1").clone();
        weekly.repeat_days = vec![1];
        assert!(m.replace_alarm(weekly, local(2026, 5, 1, 7, 0)));
        let mut single = find(&m, "r1").clone();
        single.repeat_days = Vec::new();
        assert!(m.replace_alarm(single, local(2026, 6, 1, 9, 0)));
        assert_eq!(
            find(&m, "r1").created_at,
            "2026-06-01T09:00:00",
            "回到单次应刷新排期"
        );
    }

    #[test]
    fn missed_since_single_and_weekly() {
        // PL034：上次运行后到当前分钟前是否错过
        let single = Alarm::from_json_value(&alarm_json(
            "m1",
            "单次",
            "10:00",
            serde_json::json!([]),
            "2026-06-01T09:00:00",
        ))
        .unwrap();
        let now = local(2026, 6, 1, 10, 30);
        let last = local(2026, 6, 1, 9, 30).naive_local();
        assert!(single.missed_since(last, now));
        assert!(!single.missed_since(last, local(2026, 6, 1, 10, 0)));

        let weekly = Alarm::from_json_value(&alarm_json(
            "m2",
            "周二",
            "10:00",
            serde_json::json!([1]),
            "2026-05-01T09:00:00",
        ))
        .unwrap();
        // 2026-06-02 周二：上次运行周一 09:30 -> 今天 10:00 已过，补提醒
        assert!(weekly.missed_since(last, local(2026, 6, 2, 10, 30)));
        // 周一 09:30 启动且上次运行同刻 -> 尚未到 10:00
        assert!(!weekly.missed_since(last, local(2026, 6, 1, 9, 30)));
        // 周一错过的循环不跨日补：周二不再补周一
        let monday = Alarm::from_json_value(&alarm_json(
            "m3",
            "周一",
            "10:00",
            serde_json::json!([0]),
            "2026-05-01T09:00:00",
        ))
        .unwrap();
        assert!(!monday.missed_since(last, local(2026, 6, 2, 10, 30)));
    }

    #[test]
    fn take_missed_since_removes_single_keeps_weekly() {
        // PL034：睡眠/启动共用窗口——单次删卡、循环保留
        let mut m = AlarmManager::new();
        let single = Alarm::from_json_value(&alarm_json(
            "s1",
            "单次",
            "10:00",
            serde_json::json!([]),
            "2026-06-01T09:00:00",
        ))
        .unwrap();
        let weekly = Alarm::from_json_value(&alarm_json(
            "w1",
            "周一",
            "10:00",
            serde_json::json!([0]),
            "2026-05-01T09:00:00",
        ))
        .unwrap();
        assert!(m.add_alarm(single, local(2026, 6, 1, 9, 30)));
        assert!(m.add_alarm(weekly, local(2026, 6, 1, 9, 30)));
        let missed = m.take_missed_since(
            local(2026, 6, 1, 9, 30).naive_local(),
            local(2026, 6, 1, 10, 30),
        );
        assert_eq!(missed.len(), 2);
        assert_eq!(m.alarms.len(), 1, "单次删除、循环保留");
        assert_eq!(m.alarms[0].id, "w1");
    }

    #[test]
    fn manager_load_truncates_and_disables_expired() {
        // 装载 11 条截 10（FIX004.15）+ 过期一次性自动禁用（FIX004.14）
        let mut m = AlarmManager::new();
        let mut list = Vec::new();
        for i in 0..11 {
            list.push(alarm_json(
                &format!("id{i}"),
                &format!("闹钟{i}"),
                &format!("0{}:00", i % 10),
                serde_json::json!([]),
                "2025-01-01T08:00:00",
            ));
        }
        m.from_value_list(&list, local(2026, 5, 2, 10, 0));
        assert_eq!(m.alarms.len(), 10, "超限应截断");
        // 计划日 2025-01-01/02 已过 → 全部禁用
        assert!(m.alarms.iter().all(|a| !a.enabled), "过期一次性应禁用");
        // 空条目/null/垃圾条目过滤
        let mut m2 = AlarmManager::new();
        m2.from_value_list(
            &[
                Value::Null,
                serde_json::json!({}),
                serde_json::json!("junk"),
                alarm_json(
                    "ok1",
                    "ok",
                    "07:00",
                    // FIX013.22：一次性夹具 repeat_days=[]，9999 日期真正参与过期分支
                    serde_json::json!([]),
                    "9999-12-31T00:00:00",
                ),
            ],
            local(2026, 5, 2, 10, 0),
        );
        assert_eq!(m2.alarms.len(), 1);
        assert_eq!(m2.alarms[0].label, "ok");
        assert!(m2.alarms[0].enabled, "未过期保持启用");
    }

    #[test]
    fn reenable_expired_one_time_rearms() {
        // FIX013.22：过期一次性被自动禁用后，用户再打开必须刷新 created_at
        let mut m = AlarmManager::new();
        let mut value = alarm_json(
            "once",
            "起床",
            "07:00",
            serde_json::json!([]),
            "2026-05-01T08:00:00",
        );
        value["enabled"] = serde_json::json!(false);
        m.add_alarm(
            Alarm::from_json_value(&value).unwrap(),
            local(2026, 5, 2, 10, 0),
        );
        assert!(!find(&m, "once").enabled);
        let now = local(2026, 5, 2, 10, 0);
        assert!(m.toggle_alarm("once", now));
        let alarm = find(&m, "once");
        assert!(alarm.enabled);
        assert!(
            alarm.scheduled_at().unwrap() > now.naive_local(),
            "重开后计划时刻应在未来"
        );
        assert!(alarm.created_at.starts_with("2026-05-02"));
    }

    #[test]
    fn check_alarms_dedup_same_minute() {
        // 同分钟去重：命中恰一次；跨分钟/跨天可再触发
        let mut m = AlarmManager::new();
        let a = Alarm::from_json_value(&alarm_json(
            "d1",
            "每分",
            "09:00",
            serde_json::json!([0]),
            "2026-05-01T08:00:00",
        ))
        .unwrap();
        m.add_alarm(a, local(2026, 6, 1, 8, 0));
        let hits1 = m.check_alarms(local(2026, 6, 1, 9, 0));
        let hits2 = m.check_alarms(local(2026, 6, 1, 9, 0));
        assert_eq!(hits1.len(), 1);
        assert!(hits2.is_empty(), "同分钟不应重复触发");
        // 次周同日（周一）可再触发
        let hits3 = m.check_alarms(local(2026, 6, 8, 9, 0));
        assert_eq!(hits3.len(), 1);
    }

    #[test]
    fn add_same_minute_does_not_trigger() {
        // FIX015.01：10:00 添加 10:00 周一重复闹钟，当分钟不响；下周同分钟正常响
        let mut m = AlarmManager::new();
        let now = local(2026, 12, 7, 10, 0);
        let a = Alarm::from_json_value(&alarm_json(
            "same_add",
            "添加",
            "10:00",
            serde_json::json!([0]),
            "2026-12-07T09:00:00",
        ))
        .unwrap();
        assert!(m.add_alarm(a, now));
        assert!(m.check_alarms(now).is_empty(), "当分钟添加不应立即触发");
        assert_eq!(
            m.check_alarms(local(2026, 12, 14, 10, 0)).len(),
            1,
            "下周同分钟应触发"
        );
    }

    #[test]
    fn toggle_on_same_minute_does_not_trigger() {
        // FIX015.01：禁用态添加后当分钟启用，同样不立即触发
        let mut m = AlarmManager::new();
        let now = local(2026, 12, 7, 10, 0);
        let mut a = Alarm::from_json_value(&alarm_json(
            "same_toggle",
            "启用",
            "10:00",
            serde_json::json!([0]),
            "2026-12-07T09:00:00",
        ))
        .unwrap();
        a.enabled = false;
        assert!(m.add_alarm(a, now));
        assert!(m.toggle_alarm("same_toggle", now));
        assert!(m.check_alarms(now).is_empty(), "当分钟启用不应立即触发");
        assert_eq!(m.check_alarms(local(2026, 12, 14, 10, 0)).len(), 1);
    }

    #[test]
    fn replace_same_minute_does_not_trigger() {
        // FIX015.01：编辑到当前分钟（08:00 → 10:00），同样不立即触发
        let mut m = AlarmManager::new();
        let now = local(2026, 12, 7, 10, 0);
        let a = Alarm::from_json_value(&alarm_json(
            "same_replace",
            "编辑",
            "08:00",
            serde_json::json!([0]),
            "2026-12-07T07:00:00",
        ))
        .unwrap();
        assert!(m.add_alarm(a, now));
        let mut edited = find(&m, "same_replace").clone();
        edited.time = "10:00".into();
        assert!(m.replace_alarm(edited, now));
        assert!(m.check_alarms(now).is_empty(), "当分钟编辑不应立即触发");
        assert_eq!(m.check_alarms(local(2026, 12, 14, 10, 0)).len(), 1);
    }

    #[test]
    fn draft_creation_and_roundtrip() {
        // 草稿 → 实体（id/created_at 生成 + 规范化）→ JSON 往返
        let draft = AlarmDraft {
            label: "测试".into(),
            time: "07:15".into(),
            sound_type: "preset".into(),
            sound_value: "chime".into(),
            repeat_days: vec![1],
            enabled: true,
        };
        let a = Alarm::from_draft(draft).expect("合法草稿应创建");
        assert!(!a.id.is_empty());
        assert!(!a.created_at.is_empty());
        let v = a.to_json_value();
        let back = Alarm::from_json_value(&v).expect("往返应成功");
        assert_eq!(back, a);
    }

    #[test]
    fn gen_id_burst_same_instant_unique() {
        // FIX007.1 反向验收：同刻同 pid 连续 1000 个 id 互不相同
        // （原公式取纳秒 bit32..63，粒度 2^32ns≈4.3s，同刻连发必全同）
        const NANOS: u128 = 1_760_000_000_000_000_000;
        let ids: std::collections::HashSet<String> =
            (0..1000).map(|c| gen_id_from(1234, NANOS, c)).collect();
        assert_eq!(ids.len(), 1000, "同刻 1000 个 id 必须互异");
    }

    #[test]
    fn gen_id_differs_across_pid_same_instant() {
        // FIX007.1 反向验收：不同 pid 同刻互异（椒盐位含 pid——原公式 pid 落高位被截丢）
        const NANOS: u128 = 1_760_000_000_000_000_000;
        assert_ne!(
            gen_id_from(1234, NANOS, 0),
            gen_id_from(987_654, NANOS, 0),
            "不同 pid 同刻必须互异"
        );
    }

    #[test]
    fn gen_id_real_entry_keeps_eight_hex_shape() {
        // 真实入口形态保持：8 位十六进制（uuid4[:8] 形态对齐不回归）
        let id = gen_id();
        assert_eq!(id.len(), 8);
        assert!(
            id.chars().all(|c| c.is_ascii_hexdigit()),
            "应为十六进制: {id}"
        );
    }
}
