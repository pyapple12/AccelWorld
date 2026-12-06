//! 用户配置（config/settings.py 的 Rust 对等物）
//! UserConfig serde 镜像（现役字段与 user_config.json 同 schema；Python 旧倒计时
//! 字段已按 FIX013.05 删除）+ lenient 装载 + 原子保存 + 损坏转存；
//! 默认值单源于 base.json token（default_factory 对等）

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::static_config::Static;
use crate::util::file_io;

/// 倒计时目标（PL014.06 新格式：列表化多目标）
/// FIX015.08：装载走手写 from_json_value，Deserialize derive 无生产消费，删除
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CountdownTarget {
    /// 目标名（去重键）
    pub name: String,
    /// 目标时刻（naive 本地形态 "YYYY-MM-DD HH:MM:SS"——与 Python 历史串兼容）
    pub at: String,
}

impl CountdownTarget {
    /// at 串解析（非法 None——装载期剔除依据）
    /// FIX007.10：与自由文本解析同规则，委托 parse_date_text 单源（原逐行重复实现）
    pub fn parse_at(&self) -> Option<NaiveDateTime> {
        parse_date_text(&self.at)
    }
}

/// 目标时刻串解析（三格式对齐 Python parse_target_text：19/16/10 位）
pub fn parse_date_text(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S")
        .ok()
        .or_else(|| NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").ok())
        .or_else(|| {
            NaiveDate::parse_from_str(text, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(23, 59, 59))
        })
}

/// 目标时刻 → 存储串（19 位规范形态）
pub fn format_date_text(dt: NaiveDateTime) -> String {
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// 用户配置聚合（Rust 现役配置；不再保留 Python 旧倒计时字段）
/// serde 字段名与现役 user_config.json schema 一致（持久化硬约束）
/// FIX015.08：装载走 UserConfigRaw，Deserialize derive 无生产消费，删除
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct UserConfig {
    pub time_dilation_rate: f64,
    pub theme: String,
    /// 天气城市持久化镜像（PL029：默认上海；启动/hero 变更时同步为 world_hero_city）
    pub last_city: String,
    pub world_pins: Vec<String>,
    pub window_geometry: Option<String>,
    /// 闹钟列表（JSON 透传；强类型在 AlarmManager，兼容既有存档）
    pub alarms: Vec<Value>,
    /// 倒计时目标列表（PL014.06；唯一存储形态，无旧格式兼容）
    pub countdown_targets: Vec<CountdownTarget>,
    /// 世界时钟 hero 城市（PL028；城市名，默认 world_pins 第一项）
    pub world_hero_city: String,
    /// 天气是否允许使用代理（PL027；false=仅直连）
    pub weather_use_proxy: bool,
    /// 天气代理服务器（PL027；空=跟随系统代理，支持 host:port 或 http(s)://）
    pub weather_proxy: String,
    /// 上次运行时刻（PL034：启动补提醒窗口起点；本地 ISO，空=首次运行）
    pub last_run_at: String,
    /// UI 语言（PL038）：空=未选择（首次启动检测系统语言后立即写入）
    pub language: String,
}

impl Default for UserConfig {
    /// 默认值单源：rate/theme/city/pins 全部现取 base.json token
    /// （Python default_factory 语义对等——配置期求值而非编译期常量）
    fn default() -> Self {
        let base = Static::get();
        // FIX016.35：同一 token 只解析一次，pins/hero 共用
        let default_pins = base.base_str_list("default_world_pins");
        UserConfig {
            time_dilation_rate: base.base_f64("default_rate"),
            theme: base.base_str("default_theme").to_string(),
            last_city: base.base_str("default_city").to_string(),
            world_pins: default_pins.iter().map(|p| (*p).to_string()).collect(),
            countdown_targets: Vec::new(),
            window_geometry: None,
            alarms: Vec::new(),
            world_hero_city: default_pins.first().copied().unwrap_or("").to_string(),
            weather_use_proxy: base.base_i64("default_weather_use_proxy") != 0,
            weather_proxy: base.base_str("default_weather_proxy").to_string(),
            last_run_at: String::new(),
            language: String::new(),
        }
    }
}

// 装载中间层：全字段 Option<Value>——错型值以 Value 原样进入，逐字段过滤（Python
// dataclass_from_dict 的类型校验过滤对等：类型不符剔除 → 字段默认值兜底）
#[derive(Deserialize)]
struct UserConfigRaw {
    #[serde(default)]
    time_dilation_rate: Option<Value>,
    #[serde(default)]
    theme: Option<Value>,
    #[serde(default)]
    last_city: Option<Value>,
    #[serde(default)]
    world_pins: Option<Value>,
    #[serde(default)]
    window_geometry: Option<Value>,
    #[serde(default)]
    alarms: Option<Value>,
    #[serde(default)]
    countdown_targets: Option<Value>,
    #[serde(default)]
    world_hero_city: Option<Value>,
    #[serde(default)]
    weather_use_proxy: Option<Value>,
    #[serde(default)]
    weather_proxy: Option<Value>,
    #[serde(default)]
    last_run_at: Option<Value>,
    #[serde(default)]
    language: Option<Value>,
}

impl UserConfig {
    /// 从 JSON 值 lenient 构造：未知键忽略、错型剔除、缺省兜底（Python from_dict 对等）
    pub fn from_json_value(v: &Value) -> UserConfig {
        // A005 #20：非对象输入（数组/标量/null）直接返默认值——原实现 expect 会 panic
        if !v.is_object() {
            tracing::warn!(
                "用户配置根非对象，回退默认值: {}",
                v.to_string().chars().take(32).collect::<String>()
            );
            return UserConfig::default();
        }
        let raw: UserConfigRaw = serde_json::from_value(v.clone())
            .expect("UserConfigRaw 全 Option 字段 + 前置对象判定，不会失败");
        let d = UserConfig::default();
        UserConfig {
            time_dilation_rate: raw
                .time_dilation_rate
                .and_then(num_f64)
                .unwrap_or(d.time_dilation_rate),
            theme: str_field(raw.theme, d.theme),
            last_city: str_field(raw.last_city, d.last_city),
            // world_pins 容器校验 + 元素过滤（非串剔除，FIX003.3 对等）
            world_pins: match raw.world_pins {
                Some(Value::Array(arr)) => arr
                    .into_iter()
                    .filter_map(|p| p.as_str().map(String::from))
                    .collect(),
                _ => d.world_pins,
            },
            window_geometry: opt_str_field(raw.window_geometry),
            alarms: match raw.alarms {
                Some(Value::Array(arr)) => arr,
                _ => d.alarms,
            },
            world_hero_city: str_field(raw.world_hero_city, d.world_hero_city),
            weather_use_proxy: raw
                .weather_use_proxy
                .and_then(|v| v.as_bool())
                .unwrap_or(d.weather_use_proxy),
            weather_proxy: str_field(raw.weather_proxy, d.weather_proxy),
            last_run_at: str_field(raw.last_run_at, d.last_run_at),
            language: str_field(raw.language, d.language),
            // 倒计时目标（PL014.06）：仅列表形态；旧 countdown_target 键按未知键忽略
            countdown_targets: match raw.countdown_targets {
                Some(Value::Array(arr)) => {
                    // 新格式装载：name/at 逐项校验（at 解析失败剔除 + 日志）
                    let mut list = Vec::new();
                    for item in arr {
                        let name = item
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .trim();
                        let at = item.get("at").and_then(Value::as_str).unwrap_or("").trim();
                        if name.is_empty() {
                            // FIX010.8 / FIX013.31：空名或纯空白（含非对象条目）剔除留痕
                            tracing::warn!("倒计时目标名称为空（或条目非对象），剔除");
                            continue;
                        }
                        match parse_date_text(at) {
                            Some(dt) => list.push(CountdownTarget {
                                name: name.to_string(),
                                at: format_date_text(dt),
                            }),
                            None => tracing::warn!("倒计时目标时刻非法，剔除: {name} {at:?}"),
                        }
                    }
                    list
                }
                _ => Vec::new(),
            },
        }
    }

    /// 序列化为 JSON 值（Python to_dict/asdict 对等）
    pub fn to_json_value(&self) -> Value {
        serde_json::to_value(self).expect("UserConfig 序列化不可能失败")
    }
}

/// 数值域过滤：Number（int/float 均收，bool 天然排除；serde_json 数字恒有限）
fn num_f64(v: Value) -> Option<f64> {
    v.as_f64()
}

/// 字符串域过滤：仅 String 收，其余（含 null/数值/布尔）回退默认
fn str_field(v: Option<Value>, default: String) -> String {
    match v {
        Some(Value::String(s)) => s,
        _ => default,
    }
}

/// 可选字符串域过滤：仅 String 收为 Some，其余（含 null）为 None
fn opt_str_field(v: Option<Value>) -> Option<String> {
    match v {
        Some(Value::String(s)) => Some(s),
        _ => None,
    }
}

// 损坏转存节流（Python _backup_done 模块级对等）：同进程仅转存一次，恢复后重置
static BACKUP_DONE: AtomicBool = AtomicBool::new(false);

/// 装载用户配置（Python load_config 对等）
/// 文件不存在/解析失败/结构非对象 → 存在则先转存 .bak，回退默认值
pub fn load(path: &Path) -> UserConfig {
    match file_io::read_json(path) {
        Some(v @ Value::Object(_)) => {
            BACKUP_DONE.store(false, Ordering::SeqCst);
            let mut config = UserConfig::from_json_value(&v);
            normalize_world_pins(&mut config.world_pins);
            // PL028：hero 必须落在 pins 内；旧存档无该字段（默认取 base 首项）或
            // 城市被手改移除时回落到第一项，防止 hero 城市被当作普通行删除
            if !config
                .world_pins
                .iter()
                .any(|p| p == &config.world_hero_city)
            {
                config.world_hero_city = config.world_pins.first().cloned().unwrap_or_default();
            }
            config
        }
        _ => {
            if path.exists() && !BACKUP_DONE.swap(true, Ordering::SeqCst) {
                file_io::backup_corrupted(path);
            }
            UserConfig::default()
        }
    }
}

/// world_pins 域迁移（FIX007.2 双向兼容读）：城市名保持；旧存档 IANA 串映射为
/// 城市名（FIX006.1 期 IANA 存储丢失同 tz 多城身份）；两域皆不收的值原样保留
/// （显示侧回显、走时占位）——迁移幂等，下次落盘即固化
fn normalize_world_pins(pins: &mut Vec<String>) {
    for pin in pins.iter_mut() {
        if crate::world_search::by_name(pin).is_some() {
            continue;
        }
        if let Some(name) = crate::world_search::name_of_tz(pin) {
            *pin = name.to_string();
        }
    }
    // 旧存档可含重复项、IANA 迁移后也可能同名：去重保序，避免世界页重复行
    let mut seen = std::collections::HashSet::new();
    pins.retain(|pin| seen.insert(pin.clone()));
}

/// 保存用户配置（Python save_config 对等）：原子写，白名单外/IO 失败记日志返 false
#[cfg(test)]
static FAIL_SAVE_PATH: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// 测试专用：让指定路径的保存确定失败（FIX018.06；不影响其它路径/其它测试）。
#[cfg(test)]
pub(crate) fn set_fail_save_path(path: Option<std::path::PathBuf>) {
    if let Ok(mut guard) = FAIL_SAVE_PATH.lock() {
        *guard = path;
    }
}

pub fn save(path: &Path, config: &UserConfig) -> bool {
    // FIX018.06：测试注入的定向写失败，用于覆盖补提醒主分支
    #[cfg(test)]
    if FAIL_SAVE_PATH
        .lock()
        .ok()
        .is_some_and(|p| p.as_deref() == Some(path))
    {
        return false;
    }
    match file_io::write_json(path, &config.to_json_value()) {
        Ok(()) => true,
        Err(e) => {
            // PL038：可恢复失败 warn 一条；完整原因只进 DEBUG，避免路径/IO 刷屏
            tracing::warn!("保存配置失败");
            tracing::debug!("保存配置失败详情: {e}");
            false
        }
    }
}

// ===== src/settings.rs 说明区 =====
// 输入：user_config.json 路径 + JSON 值；输出：UserConfig（字段级 lenient 装载）
// 逻辑步骤：read_json → 对象判定 → UserConfigRaw（Option<Value> 中间层）→ 逐字段
//   类型过滤（数值/字符串/数组容器）→ 缺省与错型兜底 defaults；损坏（含非对象）→
//   转存 .bak（进程内节流一次，恢复重置）→ 默认值
// 设计理由：Python dataclass_from_dict 的「白名单过滤+默认兜底」无法用 serde 派生
//   直接表达（serde 错型即整体失败），Option<Value> 中间层逐字段复刻其语义且保持
//   字段名单单源；默认值经 Default 现取 Static（default_factory 对等，token 改即生效）
// 异常处理：装载全容错不 panic（脏配置是用户数据不是编程错误）；保存失败降级 false；
//   转存失败仅日志（对齐 Python logger.error 不外抛）
// 已知偏移（登记 z.plan）：①serde_json 缩进 2 vs Python indent=4（值级等价，字节级
//   不同）；②alarms 字段为 Vec<Value> 透传（A005 #16 更正：原注"PL012 落地 Alarm
//   强类型"已过期——强类型在 AlarmManager 侧，UserConfig 仍以 JSON 形态承载存档）；
//   ③JSON 文本含 NaN/Infinity 字面量时 Python json 容忍并按脏值过滤（不转存），
//   serde_json 判解析失败走损坏转存——两路径终点同为默认值，副作用差异仅 .bak 生成与否
//   （FIX006.13：原重复的 ③「alarms 本期 Vec<Value> 透传」与 ② 自相矛盾，已删并重排）
// 关联依赖：static_config（默认值单源）/ util::file_io（原子写/转存/白名单）/
//   world_search（world_pins 的 IANA→城市名迁移）
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;

    /// 测试沙箱目录（RAII：drop 即整目录清理——与 file_io TempRoot 同款模式，
    /// 断言失败不再残留 .temp/settings）
    struct SandboxDir(PathBuf);

    impl SandboxDir {
        fn new(tag: &str) -> Self {
            // 每测试独立目录（并行测试同进程不得共用配置路径）；先清同 pid 上次残留
            // FIX015.26：项目 .temp/ 落点（用户临时目录零新增）
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../.temp/settings")
                .join(format!("{tag}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("临时目录创建失败");
            Self(dir)
        }

        fn path(&self) -> PathBuf {
            self.0.join("user_config.json")
        }
    }

    impl Drop for SandboxDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn defaults_match_python_snapshot_shape() {
        // 默认值锚点：rate 2.0 / theme auto / 上海（PL029 天气默认城市）/
        // hero=首个默认常驻城市 / 8 pins（FIX007.2：常驻集权威域 = 城市名）/ 空 target
        let d = UserConfig::default();
        assert_eq!(d.time_dilation_rate, 2.0);
        assert_eq!(d.theme, "auto");
        assert_eq!(d.last_city, "上海");
        assert_eq!(d.world_hero_city, "北京");
        assert_eq!(d.world_pins.len(), 8);
        assert_eq!(d.world_pins[0], "北京");
        assert_eq!(d.window_geometry, None);
        assert!(d.alarms.is_empty());
        assert!(d.weather_use_proxy);
        assert_eq!(d.weather_proxy, "");
        assert_eq!(d.last_run_at, "");
    }

    #[test]
    fn non_object_input_returns_defaults() {
        // A005 #20 回归：非对象根（数组/标量/null/串）返默认值且不 panic
        for bad in [
            serde_json::json!([1, 2]),
            serde_json::json!(42),
            serde_json::json!("text"),
            Value::Null,
        ] {
            let cfg = UserConfig::from_json_value(&bad);
            assert_eq!(cfg, UserConfig::default(), "非对象输入应回退默认值");
        }
    }

    #[test]
    fn dirty_field_filtering() {
        // 逐字段脏值 → 默认兜底（对齐夹具 dirty_fields 语义样本）
        let d = UserConfig::default();
        for (field, bad) in [
            ("time_dilation_rate", json!("abc")),
            ("time_dilation_rate", json!(true)),
            ("time_dilation_rate", json!(null)),
            ("time_dilation_rate", json!([1.0])),
            ("theme", json!(123)),
            ("theme", json!(null)),
            ("window_geometry", json!(std::f64::consts::PI)),
            ("alarms", json!("nope")),
            ("weather_use_proxy", json!("yes")),
            ("weather_proxy", json!(42)),
            ("language", json!(42)),
        ] {
            let v = serde_json::json!({ field: bad });
            let cfg = UserConfig::from_json_value(&v);
            match field {
                "time_dilation_rate" => assert_eq!(cfg.time_dilation_rate, d.time_dilation_rate),
                "theme" => assert_eq!(cfg.theme, d.theme),
                "window_geometry" => assert_eq!(cfg.window_geometry, None),
                "alarms" => assert!(cfg.alarms.is_empty()),
                "weather_use_proxy" => assert_eq!(cfg.weather_use_proxy, d.weather_use_proxy),
                "weather_proxy" => assert_eq!(cfg.weather_proxy, ""),
                "language" => assert_eq!(cfg.language, ""),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn world_pins_element_filter() {
        // world_pins 容器合法时仅剔除非串元素（FIX003.3 对等；from_json_value 层
        // 不做域迁移——IANA→城市名的迁移在 load 层，下一测试覆盖）
        let v = serde_json::json!({"world_pins": [1, "Asia/Tokyo", null, 2.5]});
        let cfg = UserConfig::from_json_value(&v);
        assert_eq!(cfg.world_pins, vec!["Asia/Tokyo".to_string()]);
        // 容器整体错型 → 默认 8 pins
        let v2 = serde_json::json!({"world_pins": "notalist"});
        assert_eq!(UserConfig::from_json_value(&v2).world_pins.len(), 8);
    }

    #[test]
    fn world_pins_legacy_iana_migrated_on_load() {
        // FIX007.2 双向兼容读：旧存档 IANA 串装载期迁移为城市名（下次落盘固化）；
        // 两域皆不收的值原样保留（显示回显/走时占位）
        let sandbox = SandboxDir::new("pinmigrate");
        let path = sandbox.path();
        let _db =
            crate::world_search::WorldSearch::with_path(path.with_file_name("world_cache.sqlite"));
        let legacy = serde_json::json!({
            "world_pins": ["Asia/Shanghai", "Asia/Tokyo", "Mars/Olympus"]
        });
        std::fs::write(&path, legacy.to_string()).expect("写旧存档失败");
        let cfg = load(&path);
        assert_eq!(
            cfg.world_pins,
            vec![
                "北京".to_string(),
                "东京".to_string(),
                "Mars/Olympus".to_string()
            ],
            "IANA 应迁移为城市名；未知值原样保留"
        );
        assert_eq!(cfg.world_hero_city, "北京", "旧档无 hero 时取迁移后第一项");
    }

    #[test]
    fn world_pins_duplicates_removed_on_load() {
        // FIX014 观察项：旧存档重复项与 IANA 迁移同名项去重保序
        let sandbox = SandboxDir::new("pindedup");
        let path = sandbox.path();
        let _db =
            crate::world_search::WorldSearch::with_path(path.with_file_name("world_cache.sqlite"));
        let legacy = serde_json::json!({
            "world_pins": ["北京", "Asia/Shanghai", "东京", "北京"]
        });
        std::fs::write(&path, legacy.to_string()).expect("写旧存档失败");
        assert_eq!(
            load(&path).world_pins,
            vec!["北京".to_string(), "东京".to_string()],
            "重复项与迁移同名项应只保留首次出现"
        );
    }

    #[test]
    fn world_hero_falls_back_into_pins_on_load() {
        // PL028：旧档无 world_hero_city 而 pins 已改过时，hero 不得停留在 base 首项
        let sandbox = SandboxDir::new("heromigrate");
        let path = sandbox.path();
        let legacy = serde_json::json!({"world_pins": ["东京"]});
        std::fs::write(&path, legacy.to_string()).expect("写旧存档失败");
        assert_eq!(load(&path).world_hero_city, "东京");

        let empty = serde_json::json!({"world_pins": []});
        std::fs::write(&path, empty.to_string()).expect("写空列表失败");
        assert_eq!(load(&path).world_hero_city, "");
    }

    #[test]
    fn int_rate_accepted_as_float() {
        // JSON 整数倍率收为 f64（Python float 字段收 int 对等）
        let v = serde_json::json!({"time_dilation_rate": 3});
        assert_eq!(UserConfig::from_json_value(&v).time_dilation_rate, 3.0);
    }

    #[test]
    fn save_load_roundtrip_local() {
        // 本地往返：保存 → 重读等价（原子写 + lenient 装载链路）
        let sandbox = SandboxDir::new("roundtrip");
        let path = sandbox.path();
        let cfg = UserConfig {
            time_dilation_rate: 3.5,
            theme: "dark".into(),
            last_city: "上海".into(),
            world_pins: vec!["北京".into(), "纽约".into()],
            world_hero_city: "北京".into(),
            window_geometry: Some("SGVsbG8=".into()),
            alarms: vec![serde_json::json!({"label": "起床", "time": "07:30"})],
            countdown_targets: Vec::new(),
            weather_use_proxy: true,
            weather_proxy: String::new(),
            last_run_at: String::new(),
            language: "zh-CN".into(),
        };
        assert!(save(&path, &cfg));
        assert_eq!(load(&path), cfg);
    }

    #[test]
    fn countdown_at_trims_surrounding_whitespace() {
        // FIX016.36：手改/旧档 at 首尾空白不应导致目标被剔除
        let cfg = UserConfig::from_json_value(&serde_json::json!({
            "countdown_targets": [{"name": "空格", "at": " 2027-05-01 10:00 "}]
        }));
        assert_eq!(cfg.countdown_targets.len(), 1, "首尾空白不应剔除");
        assert_eq!(cfg.countdown_targets[0].at, "2027-05-01 10:00:00");
    }

    #[test]
    fn countdown_targets_list_only_no_legacy_migration() {
        // FIX013.05：程序从未发布——旧 countdown_target 键按未知键忽略，不迁移、不复活
        let cfg_from = |payload: Value| {
            let sandbox = SandboxDir::new("cdlist");
            let path = sandbox.path();
            let mut base = UserConfig::default().to_json_value();
            for (k, v) in payload.as_object().expect("对象") {
                base[k] = v.clone();
            }
            std::fs::write(&path, serde_json::to_string(&base).expect("序列化")).expect("写入");
            load(&path)
        };
        let cfg = cfg_from(serde_json::json!({"countdown_target": "2027-02-06 08:00:00"}));
        assert!(
            cfg.countdown_targets.is_empty(),
            "旧 countdown_target 不得再迁入列表"
        );
        // 新格式脏项剔除：非法 at 剔除 + 空名剔除
        let cfg = cfg_from(serde_json::json!({
            "countdown_targets": [
                {"name": "好", "at": "2027-05-01 10:00"},
                {"name": "坏时刻", "at": "垃圾"},
                {"at": "2027-05-01 10:00"}
            ]
        }));
        assert_eq!(cfg.countdown_targets.len(), 1);
        assert_eq!(cfg.countdown_targets[0].name, "好");
        assert_eq!(
            cfg.countdown_targets[0].at, "2027-05-01 10:00:00",
            "16 位补秒规范化"
        );
        // 保存 → 重读 roundtrip（列表持久化）
        let sandbox = SandboxDir::new("cdroundtrip");
        let path = sandbox.path();
        assert!(save(&path, &cfg));
        let reloaded = load(&path);
        assert_eq!(reloaded.countdown_targets, cfg.countdown_targets);
    }

    #[test]
    fn corrupt_file_backed_up_and_defaults_restored() {
        // 损坏 → .bak 转存 + 默认值（Python FIX001.2 语义）
        let sandbox = SandboxDir::new("corrupt");
        let path = sandbox.path();
        fs::write(&path, "{ this is not json !!!").expect("写入失败");
        let cfg = load(&path);
        assert_eq!(cfg, UserConfig::default());
        let bak = path.with_file_name("user_config.json.bak");
        assert!(bak.exists());
        assert_eq!(
            fs::read_to_string(&bak).expect("bak 应可读"),
            "{ this is not json !!!"
        );
    }

    #[test]
    fn missing_file_returns_defaults() {
        // 不存在 → 默认值且不转存
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.temp/settings")
            .join(format!("ghost_{}", std::process::id()));
        let path = dir.join("ghost.json");
        assert_eq!(load(&path), UserConfig::default());
        assert!(!path.with_file_name("ghost.json.bak").exists());
    }
}
