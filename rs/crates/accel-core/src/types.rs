//! 跨层 DTO 类型（interface/types.py 的 Rust 对等物）
//! TimeInfo/WeatherData 随 PL011.10/.11 落地；命令/事件枚举与偏好聚合随 PL011.13 落地

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::alarm::{Alarm, AlarmDraft};
use crate::world_search::WorldCityEntry;

/// 农历结构化部件（PATCH001）：页头直接消费，不再反向拆 `lunar_info` 拼装串
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LunarParts {
    /// 年（生肖）月日主体（不含时辰），如"丙午年（马年）八月十三"
    pub date: String,
    /// 月相，如"渐盈凸月"
    pub phase: String,
    /// 财神方向，如"正北"
    pub cai_shen: String,
    /// 八卦方位，如"坎位"
    pub position: String,
}

/// 时间信息快照（Python TimeInfo dataclass 镜像）
/// 时间域字段随 PL011.10 落地；chinese_date/lunar_info 农历域字段随 PL012 扩入
#[derive(Debug, Clone, PartialEq)]
pub struct TimeInfo {
    /// 标准日期时间字符串（"YYYY-MM-DD HH:MM:SS"，本地墙钟）
    pub standard_datetime: String,
    /// 自定义（加速）时间字符串（"HH:MM:SS"，小时可超 24，整数日长回绕）
    pub custom_time: String,
    /// 中文日期字符串（"YYYY年MM月DD日 星期X"，PL012 扩入，按日缓存）
    pub chinese_date: String,
    /// 农历展示文本（拼装契约见 chinese_calendar，PL012 扩入，按日缓存 + 时辰现算）
    pub lunar_info: String,
    /// 农历结构化部件（PATCH001：页头直接消费）
    pub lunar_parts: LunarParts,
    /// 当前时辰（由墙钟小时现算，不受日缓存影响）
    pub lunar_shichen: String,
    /// 今日宜（黄历，PL020 扩入）
    pub lunar_yi: Vec<String>,
    /// 今日忌（黄历，PL020 扩入）
    pub lunar_ji: Vec<String>,
    /// 今日节气（无则空串，页头日期 tooltip 用）
    pub lunar_jieqi: String,
    /// 今日节日（无则空串，页头日期 tooltip 用）
    pub lunar_festival: String,
    /// 时间膨胀倍率百分比（rate × 100）
    pub dilation_percentage: f64,
    /// 膨胀后一天的小时数（与钟面回绕同口径的整数日长，浮点呈现）
    pub expanded_hours_per_day: f64,
    /// 加速后当天剩余小时数（整数日长口径，负值钳 0）
    pub remaining_hours: f64,
    /// 整数日长（int(24×rate)，钟面回绕模数）
    pub day_hours: i64,
    /// 刷新周期毫秒（min(clock_tick_ms, 1000/rate)，下钳 1）
    pub tick_ms: i64,
}

/// 逐小时点（PL014.11）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HourlyPoint {
    /// "YYYY-MM-DDTHH:MM"
    pub time: String,
    /// 温度（℃）
    pub temperature: f64,
    /// 降水概率（%）
    pub precip_prob: f64,
}

/// 七日概要点（PL014.11；PL029 增加每日天气码供七日图标）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DailyPoint {
    /// "YYYY-MM-DD"
    pub date: String,
    /// 当日 WMO 天气代码（PL029：七日行天气图标）
    pub weather_code: i64,
    /// 最高温（℃）
    pub t_max: f64,
    /// 最低温（℃）
    pub t_min: f64,
    /// 日出（"YYYY-MM-DDTHH:MM"）
    pub sunrise: String,
    /// 日落
    pub sunset: String,
}

/// 天气信息快照（Python WeatherData dataclass 镜像 + PL014.11 扩展）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WeatherData {
    /// 温度（℃）
    pub temperature: f64,
    /// 相对湿度（%）
    pub humidity: f64,
    /// 风速（km/h）
    pub wind_speed: f64,
    /// 体感温度（℃）
    pub apparent_temperature: f64,
    /// WMO 天气代码（查表键；非整数标量按未知码归一，见 weather.rs 说明）
    pub weather_code: i64,
    /// 中文短名（如"晴"；未知码回退"未知"）
    pub weather: String,
    /// 中文完整描述
    pub description: String,
    /// emoji 图标
    pub icon: String,
    /// 逐小时 24 点（PL014.11）
    #[serde(default)]
    pub hourly: Vec<HourlyPoint>,
    /// 七日概要（PL014.11）
    #[serde(default)]
    pub daily: Vec<DailyPoint>,
}

/// UI 会话偏好快照（现役字段；Python 旧倒计时字段已按 FIX013.05 删除）
#[derive(Debug, Clone, PartialEq)]
pub struct UiPreferences {
    /// 主题偏好三态（auto=跟随系统/light/dark；非法值由接口归一化回退默认）
    pub theme: String,
    /// 天气城市持久化镜像（PL029：跟随世界页 hero；缺省回退 default_city）
    pub last_city: String,
    /// 世界时钟 hero 城市（PL028）
    pub world_hero_city: String,
    /// 天气是否允许使用代理（PL027；false=仅直连）
    pub weather_use_proxy: bool,
    /// 天气代理服务器（PL027；空=跟随系统代理）
    pub weather_proxy: String,
    /// UI 语言（PL038；当前生效值，System 模式下由系统语言解析）
    pub language: Language,
    /// UI 语言选择模式（PL038.14：系统 / 中文 / 英文，三按钮）
    pub language_mode: LanguageMode,
}

/// UI 语言选择模式（PL038.14）：系统每次启动跟随系统；中文/英文永久固定
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanguageMode {
    #[default]
    System,
    ZhCn,
    EnUs,
}

impl LanguageMode {
    /// 存储串单源（system / zh-CN / en-US）
    pub fn as_str(self) -> &'static str {
        match self {
            LanguageMode::System => "system",
            LanguageMode::ZhCn => "zh-CN",
            LanguageMode::EnUs => "en-US",
        }
    }

    /// 存储串解析（兼容旧档 zh-CN / en-US；空/非法 None）
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "system" => Some(LanguageMode::System),
            "zh-CN" => Some(LanguageMode::ZhCn),
            "en-US" => Some(LanguageMode::EnUs),
            _ => None,
        }
    }

    /// 解析为实际界面语言：System 取当前系统检测值，其余取固定值
    pub fn resolve(self, system: Language) -> Language {
        match self {
            LanguageMode::System => system,
            LanguageMode::ZhCn => Language::ZhCn,
            LanguageMode::EnUs => Language::EnUs,
        }
    }
}

/// UI 语言（PL038）：首发 zh-CN / en-US；其他系统语言回退 en-US
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    ZhCn,
    EnUs,
}

impl Language {
    /// 存储串单源（user_config.json / i18n 目录名）
    pub fn as_str(self) -> &'static str {
        match self {
            Language::ZhCn => "zh-CN",
            Language::EnUs => "en-US",
        }
    }

    /// 存储串解析（as_str 逆映射；非法 None）
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "zh-CN" => Some(Language::ZhCn),
            "en-US" => Some(Language::EnUs),
            _ => None,
        }
    }

    /// 系统 UI 语言标签 → 首发语言：zh-* → zh-CN，en-* → en-US，其他 → en-US
    pub fn from_system_tag(tag: &str) -> Self {
        let tag = tag.trim().replace('_', "-").to_ascii_lowercase();
        if tag.starts_with("zh") {
            Language::ZhCn
        } else {
            Language::EnUs
        }
    }

    /// 原子存储下标（0=zh-CN / 1=en-US）
    pub fn index(self) -> u8 {
        match self {
            Language::ZhCn => 0,
            Language::EnUs => 1,
        }
    }

    /// 下标还原（越界回退 en-US）
    pub fn from_index(index: u8) -> Self {
        match index {
            0 => Language::ZhCn,
            _ => Language::EnUs,
        }
    }
}

/// 用户可见错误码（PL038）：core 只给码 + 参数，短文案由 app 查词条；
/// 原始错误只写日志，不进 UI。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorCode {
    /// 配置/几何保存失败
    SaveFailed,
    /// 网络不可用（请求失败/超时/代理不可达）
    NetworkUnavailable,
    /// 输入无效（超长搜索词等）
    InvalidInput,
    /// 城市不存在
    CityNotFound,
    /// 同时间同标签闹钟已存在
    DuplicateAlarm,
    /// 倒计时目标早于当前时刻
    CountdownPast,
    /// 未预期失败（短句兜底）
    Unknown,
}

/// 主题偏好枚举（配置解析/偏好快照；SetTheme 命令已随 PATCH001 退役）
/// FIX011.14：存储串单源 as_str/parse——原 interface THEME_CHOICES/SetTheme
/// 映射/serde rename 三处字面量平行（serde 声明宏无法引用方法，靠本表锚定同步）
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    Auto,
    Light,
    Dark,
}

impl ThemePref {
    /// 存储串单源（与 serde rename_all = "lowercase" 同形——改动两处必须同步）
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemePref::Auto => "auto",
            ThemePref::Light => "light",
            ThemePref::Dark => "dark",
        }
    }

    /// 存储串解析（as_str 逆映射；非法 None——装载归一化回退默认的依据）
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(ThemePref::Auto),
            "light" => Some(ThemePref::Light),
            "dark" => Some(ThemePref::Dark),
            _ => None,
        }
    }
}

// ===== 信号总线协议 v1（z.plan 修订二·C，全部变体一次定义）=====

/// UI → 后端（意图）：前端一切写操作的单一出口
#[derive(Debug, Clone)]
pub enum FrontendCommand {
    /// 实时生效（滑杆拖动，不落盘——对齐 set_rate 轻量路径）
    SetRate(f64),
    /// 内聚落盘（校验+重建+持久化——总线 ApplyRate 保存路径）
    ApplyRate(f64),
    RefreshWeather {
        city: String,
        force: bool,
    },
    /// 世界时钟城市搜索（PL028；本地命中/缓存/geocoding 异步回推）
    SearchWorldCity(String),
    /// 添加世界城市（PATCH001：统一走 AddWorldCityEntry，内置名由后端内置优先）
    AddWorldCityEntry(WorldCityEntry),
    /// 设置世界时钟 hero 城市（PL028）
    SetWorldHero(String),
    AddAlarm(AlarmDraft),
    RemoveAlarm(String),
    ReplaceAlarm(Alarm),
    ToggleAlarm(String),
    /// 启动/覆盖一次性快速闹钟（PL033：仅内存倒计时，不生成闹钟卡）
    StartQuickAlarm {
        duration_secs: i64,
    },
    /// 取消一次性快速闹钟（PL033.09：Hero 重置图标；不响铃、不通知）
    CancelQuickAlarm,
    /// 启动后补提醒检查（PL034：错过的单次删卡、循环保留）
    CheckMissedAlarms,
    AddCountdownTarget {
        name: String,
        at: DateTime<Local>,
    },
    RemoveCountdownTarget(String),
    RemoveWorldCity(String),
    /// 天气代理设置（PL027）：enabled=false 仅直连；server 空=系统探测
    SetWeatherProxy {
        enabled: bool,
        server: String,
    },
    /// UI 语言切换（PL038.14：系统/中文/英文三态；先落盘，成功才回推）
    SetLanguage(LanguageMode),
    /// 窗口几何存档（UIR：退出前保存 "x,y,w,h"，启动恢复——UIR.7 几何记忆）
    SetWindowGeometry {
        geometry: String,
    },
    /// 立即汇总落盘（退出前保存）；request_id 用于回执身份（0=非退出/热键保存）
    SaveNow {
        request_id: u64,
    },
    Quit,
}

/// 后端 → UI（事实）：UI 无状态重建，一切以后端回推为准
#[derive(Debug, Clone)]
pub enum BackendEvent {
    /// 按倍率节奏推送的时间快照
    Tick(TimeInfo),
    WeatherUpdated {
        city: String,
        data: WeatherData,
    },
    WeatherFailed {
        city: String,
        /// PL038：只回推错误码 + 参数，原始错误只写日志
        reason: ErrorCode,
    },
    /// 世界时钟搜索候选（PL028；本地/缓存/geocoding 结果）
    WorldCityCandidates {
        query: String,
        results: Vec<WorldCityEntry>,
        error: Option<ErrorCode>,
    },
    AlarmTriggered(Alarm),
    /// 一次性快速闹钟已启动（PL033：UI 据此显示倒计时）
    QuickAlarmStarted {
        target: DateTime<Local>,
    },
    /// 一次性快速闹钟到点（只发一次；UI 清空目标并恢复空态）
    QuickAlarmTriggered {
        target: DateTime<Local>,
    },
    /// 一次性快速闹钟被用户重置（不响铃、不通知；UI 清空目标）
    QuickAlarmCancelled,
    /// 启动补提醒（PL034：每张错过闹钟一次；单次卡已由后端删除）
    MissedAlarms(Vec<Alarm>),
    /// 列表变更后回推全量（UI 无状态重建）
    AlarmsChanged(Vec<Alarm>),
    ConfigSaved(bool),
    /// 语言切换回执（PL038.14）：mode=选择模式，language=解析后的实际语言
    LanguageChanged {
        mode: LanguageMode,
        language: Language,
        saved: bool,
    },
    /// SaveNow 专用回执（FIX014.4）：request_id 与命令一致，避免几何等 ConfigSaved 冒充
    SaveNowDone {
        request_id: u64,
        ok: bool,
    },
    RateChanged(f64),
    /// 倍率被拒（越界/非法）——A005 #19：失败也必须回推，UI 据此回退乐观更新
    RateRejected(f64),
}

// ===== src/types.rs 说明区 =====
// 输入：无（纯数据定义）；输出：跨层 DTO + 信号总线协议两枚举（全七域一次列全）
// 设计理由：Python 侧 types.py 是后端 DTO 的 re-export 转出层；Rust 侧本文件即
//   DTO 唯一定义处（避免 re-export 间接层）；serde 命名与 user_config.json schema
//   一致；FrontendCommand/BackendEvent 按 z.plan 修订二·C 逐变体定义——PL011
//   实现时钟/倍率/天气三域分发，闹钟/倒计时/世界城市域随 PL012/PL014 接线，
//   枚举形状定死即不再变动（协议 v1）；DateTime<Local> 负载可直接 serde 往返
// A005 #4 修订（2026-10-18）：删除从未接线的 AddWeatherCity/RemoveWeatherCity，
//   新增 SetWeatherCity（单城市模型的换城入口）；命令分发 match 已穷尽——新增
//   变体不接线即编译失败（协议演进由编译器强制）
// PL029（2026-11-22）：SetWeatherCity 退役——天气城市跟随世界页 hero，换城入口
//   由 SetWorldHero 承担；last_city 只作持久化镜像
// 协议 v1.1（2026-10-23，UIR.7）：FrontendCommand 扩 SetWindowGeometry（窗口
//   几何记忆契约，17 变体——「协议 v1 定死」自本条起为「演进须登记」口径）
// 协议 v1.2（2026-11-20，PL027）：FrontendCommand 扩 SetWeatherProxy（18 变体）
// 协议 v1.3（2026-11-22，PL029）：退役 SetWeatherCity（20 变体——PL028 已扩三变体）
// 协议 v1.4（2026-12-02，PL033）：FrontendCommand 扩 StartQuickAlarm；BackendEvent
//   扩 QuickAlarmStarted / QuickAlarmTriggered（一次性快速闹钟，仅内存不持久化）
// 协议 v1.5（2026-12-02，PL033.09）：FrontendCommand 扩 CancelQuickAlarm；
//   BackendEvent 扩 QuickAlarmCancelled（Hero 重置图标清空目标，不响铃）
// 协议 v1.6（2026-12-03，PL034）：FrontendCommand 扩 CheckMissedAlarms；
//   BackendEvent 扩 MissedAlarms（启动补提醒；单次卡后端删除）
// 协议 v1.6 补记（2026-12-02，PATCH001）：退役 AddWorldCity（统一 AddWorldCityEntry，
//   内置名由后端内置优先）与 SetTheme（仅深色定案后零生产调用）
// 协议 v1.7（2026-12-04，FIX014.4）：SaveNow 带 request_id；BackendEvent 扩
//   SaveNowDone（退出保存专用回执，避免几何 ConfigSaved 提前放行）
// 协议 v1.8（2026-12-06，PL038）：FrontendCommand 扩 SetLanguage；BackendEvent 扩
//   LanguageChanged；WeatherFailed.reason / WorldCityCandidates.error 改 ErrorCode
// 关联依赖：serde/chrono/alarm（数据形状）/world_search（城市条目）；
// 消费方：interface（分发）/ app bus
#[cfg(test)]
mod tests {
    use super::ThemePref;

    #[test]
    fn theme_pref_serde_matches_as_str() {
        // FIX012.05（A012 #5）验收：serde rename 形态与 as_str/parse 锚定——
        // derive 零生产消费，注释承诺的「rename 与 as_str 同形」须有可失败测试
        for (pref, text) in [
            (ThemePref::Auto, "auto"),
            (ThemePref::Light, "light"),
            (ThemePref::Dark, "dark"),
        ] {
            assert_eq!(
                serde_json::to_value(pref).unwrap(),
                serde_json::json!(text),
                "serde 形态漂移：{text}"
            );
            assert_eq!(
                serde_json::from_value::<ThemePref>(serde_json::json!(text)).unwrap(),
                pref,
                "serde 逆形态漂移：{text}"
            );
            assert_eq!(pref.as_str(), text);
            assert_eq!(ThemePref::parse(text), Some(pref));
        }
        assert_eq!(ThemePref::parse("night"), None, "非法串应拒绝");
    }

    #[test]
    fn language_parse_and_system_mapping() {
        use super::Language;
        assert_eq!(Language::ZhCn.as_str(), "zh-CN");
        assert_eq!(Language::EnUs.as_str(), "en-US");
        assert_eq!(Language::parse("zh-CN"), Some(Language::ZhCn));
        assert_eq!(Language::parse("en-US"), Some(Language::EnUs));
        assert_eq!(Language::parse("ja-JP"), None);
        assert_eq!(Language::parse(""), None);
        for (tag, expected) in [
            ("zh-CN", Language::ZhCn),
            ("zh-TW", Language::ZhCn),
            ("zh-HK", Language::ZhCn),
            ("zh-Hans", Language::ZhCn),
            ("en-US", Language::EnUs),
            ("en-GB", Language::EnUs),
            ("ja-JP", Language::EnUs),
            ("fr-FR", Language::EnUs),
            ("", Language::EnUs),
        ] {
            assert_eq!(Language::from_system_tag(tag), expected, "{tag}");
        }
        assert_eq!(Language::from_system_tag("zh_CN"), Language::ZhCn);
        assert_eq!(Language::from_index(0), Language::ZhCn);
        assert_eq!(Language::from_index(1), Language::EnUs);
        assert_eq!(Language::from_index(9), Language::EnUs);
    }
}
