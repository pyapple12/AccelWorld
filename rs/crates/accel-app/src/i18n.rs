//! 应用词条入口（PL038）：转发 core 词条表与当前语言，页面只从这里取文案。

use std::collections::BTreeMap;
use std::sync::OnceLock;

pub use accel_core::Keys;
pub use accel_core::i18n::{fill, set_language, t, t_count, tr};
pub use accel_core::types::Language;

use chrono::Datelike;

const HOLIDAYS_EN_JSON: &str = include_str!("../../../config/static/holidays_en.json");

/// 公共节日中文名 → 英文（PL038.18：只译公共节日；节气/农历术语仍回退中文）
fn holidays_en() -> &'static BTreeMap<String, String> {
    static MAP: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| serde_json::from_str(HOLIDAYS_EN_JSON).expect("holidays_en.json 解析失败"))
}

/// 节日显示名：中文原样；英文查公共节日表，未知回退中文
pub fn holiday_name(name: &str) -> String {
    if accel_core::i18n::language() == Language::ZhCn {
        return name.to_string();
    }
    holidays_en()
        .get(name)
        .cloned()
        .unwrap_or_else(|| name.to_string())
}

/// 错误码 → 短句（PL038：UI 不显示 path/URL/IO/serde/reqwest 原文）
pub fn error_text(code: &accel_core::types::ErrorCode) -> &'static str {
    use accel_core::types::ErrorCode as E;
    match code {
        E::SaveFailed => t(Keys::ErrorSaveFailed),
        E::NetworkUnavailable => t(Keys::ErrorNetwork),
        E::InvalidInput => t(Keys::ErrorInvalidInput),
        E::CityNotFound => t(Keys::ErrorCityNotFound),
        E::DuplicateAlarm => t(Keys::ErrorDuplicateAlarm),
        E::CountdownPast => t(Keys::ErrorCountdownPast),
        E::Unknown => t(Keys::ErrorUnknown),
    }
}

/// 当前语言的产品名
pub fn product_name() -> &'static str {
    t(Keys::AppName)
}

/// 默认闹钟标签（未命名）按当前语言显示；用户自定义标签原样返回。
/// 数据层仍存中文哨兵“新闹钟”，避免重复判定随语言漂移。
pub fn alarm_label(label: &str) -> String {
    let trimmed = label.trim();
    if trimmed == "新闹钟" || trimmed == "New alarm" {
        t(Keys::AlarmDefaultLabel).to_string()
    } else {
        label.to_string()
    }
}

/// ISO 日期 "YYYY-MM-DD" → 当前语言的周几（解析失败返回空串）
pub fn weekday_short(date: &str) -> &'static str {
    let Ok(d) = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d") else {
        return "";
    };
    match accel_core::i18n::language() {
        Language::ZhCn => match d.weekday() {
            chrono::Weekday::Mon => "周一",
            chrono::Weekday::Tue => "周二",
            chrono::Weekday::Wed => "周三",
            chrono::Weekday::Thu => "周四",
            chrono::Weekday::Fri => "周五",
            chrono::Weekday::Sat => "周六",
            chrono::Weekday::Sun => "周日",
        },
        Language::EnUs => match d.weekday() {
            chrono::Weekday::Mon => "Mon",
            chrono::Weekday::Tue => "Tue",
            chrono::Weekday::Wed => "Wed",
            chrono::Weekday::Thu => "Thu",
            chrono::Weekday::Fri => "Fri",
            chrono::Weekday::Sat => "Sat",
            chrono::Weekday::Sun => "Sun",
        },
    }
}

/// ISO 日期 → "YYYY-MM-DD 周几"（当前语言；本地静态表，不引 chrono locale）
pub fn format_iso_date(date: &str) -> String {
    let wd = weekday_short(date);
    if wd.is_empty() {
        date.to_string()
    } else {
        format!("{date} {wd}")
    }
}

// ===== 说明区 =====
// 输入：core::i18n 的 Keys/词条表/当前语言
// 输出：页面可用的 t(key) / fill / error_text
// 逻辑步骤：编译器生成 Keys → core 查表 → app 直接消费
// 设计理由：页面不接触原始 JSON 与语言判断，错误码到短句只在这一处映射
// 异常处理：缺 key 由 core 回退并告警；错误码枚举穷尽匹配
// 关联配置：rs/config/static/i18n/*.json；消费方：pages/widgets/platform/window
