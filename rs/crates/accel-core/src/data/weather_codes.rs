//! 天气代码表（data/weather_codes.py 的 Rust 对等物）
//! include_str 嵌入 rs/data/weather_codes.json（码序），WMO 码 → 中文信息检索

use std::sync::OnceLock;

use serde::Deserialize;

// 天气码信息（中文短名/emoji/完整描述，借用自嵌入 JSON）
#[derive(Debug, Deserialize, Clone, Copy)]
pub struct WeatherCodeInfo {
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
}

// 未知天气代码兜底（Python UNKNOWN_WEATHER 对等：未知/🌡️/未知天气）
const UNKNOWN_WEATHER: WeatherCodeInfo = WeatherCodeInfo {
    name: "未知",
    icon: "🌡️",
    description: "未知天气",
};

const WEATHER_CODES_JSON: &str = include_str!("../../../../data/weather_codes.json");

// 码表行（平铺字段；不用 serde(flatten)——其与借用 &str 的不变性冲突）
#[derive(Debug, Deserialize)]
pub struct CodeRow {
    code: i64,
    name: &'static str,
    icon: &'static str,
    description: &'static str,
}

static CODES: OnceLock<Vec<CodeRow>> = OnceLock::new();

/// 全表（码升序）
pub fn all() -> &'static [CodeRow] {
    CODES.get_or_init(|| {
        serde_json::from_str(WEATHER_CODES_JSON)
            .expect("weather_codes.json 解析失败（嵌入产物损坏）")
    })
}

/// WMO 码 → 信息（Python WEATHER_CODE_INFO.get(code, UNKNOWN_WEATHER) 对等）
pub fn lookup(code: i64) -> WeatherCodeInfo {
    all()
        .iter()
        .find(|r| r.code == code)
        .map(|r| WeatherCodeInfo {
            name: r.name,
            icon: r.icon,
            description: r.description,
        })
        .unwrap_or(UNKNOWN_WEATHER)
}

/// 天气现象类别（PATCH001：图标语义单源，app 只映射矢量图标）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherKind {
    Clear,
    Cloud,
    Fog,
    Rain,
    Snow,
    Storm,
}

/// WMO 码 → 现象类别（码段与 Open-Meteo 一致；未知码回退 Cloud）
pub fn kind(code: i64) -> WeatherKind {
    match code {
        0..=2 => WeatherKind::Clear,
        3 => WeatherKind::Cloud,
        45 | 48 => WeatherKind::Fog,
        51..=67 | 80..=82 => WeatherKind::Rain,
        71..=77 | 85 | 86 => WeatherKind::Snow,
        95..=99 => WeatherKind::Storm,
        _ => WeatherKind::Cloud,
    }
}

#[cfg(test)]
mod tests {
    use super::{WeatherKind, all, kind, lookup};

    #[test]
    fn entry_count_and_anchor() {
        // 条目数（夹具：28 码）与首尾锚定
        assert_eq!(all().len(), 28);
        assert_eq!(all()[0].code, 0);
        assert_eq!(all()[27].code, 99);
    }

    #[test]
    fn lookup_known_and_unknown() {
        // 样例值（夹具锚点：码 0 晴 / 95 雷暴；未知码走兜底）
        let sunny = lookup(0);
        assert_eq!(
            (sunny.name, sunny.icon, sunny.description),
            ("晴", "☀️", "晴朗无云")
        );
        assert_eq!(lookup(95).name, "雷暴");
        assert_eq!(lookup(99).description, "雷暴伴大冰雹");
        assert_eq!(lookup(42).name, "未知");
        assert_eq!(lookup(999).description, "未知天气");
        assert_eq!(lookup(-1).icon, "🌡️");
        // PATCH001：现象类别码段边界
        assert_eq!(kind(0), WeatherKind::Clear);
        assert_eq!(kind(3), WeatherKind::Cloud);
        assert_eq!(kind(45), WeatherKind::Fog);
        assert_eq!(kind(61), WeatherKind::Rain);
        assert_eq!(kind(80), WeatherKind::Rain);
        assert_eq!(kind(71), WeatherKind::Snow);
        assert_eq!(kind(95), WeatherKind::Storm);
        assert_eq!(kind(42), WeatherKind::Cloud);
    }
}

// ===== src/data/weather_codes.rs 说明区 =====
// 输入：rs/data/weather_codes.json（编译期嵌入，28 码升序与 Python WEATHER_CODE_INFO 一致）
// 输出：lookup(code)（未知码回退 UNKNOWN_WEATHER 兜底）/all()/kind(code)
//   （FIX007.10：UNKNOWN_WEATHER 常量仅 lookup 兜底与单测消费；app 经 kind() 消费）
// 逻辑步骤：OnceLock 惰性解析 → 码查找（CodeRow 平铺字段——serde flatten 与借用
//   &str 不变性冲突的实证规避）→ WeatherCodeInfo 复制出
// 设计理由：WMO 码 → 中文短名/emoji/描述单表（Python S2 合并决策延续）；
//   未知码回退语义与 Python get(code, UNKNOWN_WEATHER) 对等
// 异常处理：JSON 解析失败 expect 快速失败（嵌入产物损坏级）
// 关联配置：rs/data/weather_codes.json；消费方：weather 解析层（scalar_code_key 查表）
