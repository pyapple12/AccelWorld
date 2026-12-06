//! 词条表（PL038）：编译期嵌入 zh-CN / en-US 两份 JSON，按当前语言查表。
//! `Keys` 由 build.rs 从 zh-CN.json 生成；缺 key 回退 zh-CN，仍缺返回 key 并告警。

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::types::Language;

include!(concat!(env!("OUT_DIR"), "/i18n_keys.rs"));

const ZH_JSON: &str = include_str!("../../../config/static/i18n/zh-CN.json");
const EN_JSON: &str = include_str!("../../../config/static/i18n/en-US.json");

/// 解析词条 JSON（扁平 string→string；损坏即 panic，属构建产物错误）
fn parse(raw: &str, name: &str) -> BTreeMap<String, String> {
    serde_json::from_str(raw).unwrap_or_else(|e| panic!("{name} 解析失败: {e}"))
}

/// 中文词条表（OnceLock 惰性解析）
fn zh_map() -> &'static BTreeMap<String, String> {
    static MAP: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| parse(ZH_JSON, "zh-CN.json"))
}

/// 英文词条表（OnceLock 惰性解析）
fn en_map() -> &'static BTreeMap<String, String> {
    static MAP: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| parse(EN_JSON, "en-US.json"))
}

/// 当前语言（进程级；启动与切换时由 app 写入）
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// 写入当前语言（启动首帧前 / 切换回执后）
pub fn set_language(lang: Language) {
    CURRENT.store(lang.index(), Ordering::Relaxed);
}

/// 读取当前语言
pub fn language() -> Language {
    Language::from_index(CURRENT.load(Ordering::Relaxed))
}

/// 查表（纯函数，测试可注入两张表）：选中语言优先，缺 key 回退 zh-CN
fn resolve<'a>(
    zh: &'a BTreeMap<String, String>,
    en: &'a BTreeMap<String, String>,
    lang: Language,
    key: &str,
) -> Option<&'a str> {
    let primary = match lang {
        Language::ZhCn => zh,
        Language::EnUs => en,
    };
    primary.get(key).or_else(|| zh.get(key)).map(String::as_str)
}

/// 指定语言查词条（不读全局；测试与跨语言场景用）
pub fn tr(lang: Language, key: Keys) -> &'static str {
    let name = key.as_str();
    resolve(zh_map(), en_map(), lang, name).unwrap_or_else(|| {
        tracing::warn!("缺词条: {name}");
        name
    })
}

/// 当前语言查词条（UI 唯一入口）
pub fn t(key: Keys) -> &'static str {
    tr(language(), key)
}

/// 占位符替换（`{name}`）；未提供的占位符保持原样，禁止拼接翻译片段
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// 英文复数：n==1 取 one，其余取 other；中文两键同值
pub fn t_count(one: Keys, other: Keys, n: i64) -> &'static str {
    if n == 1 { t(one) } else { t(other) }
}

/// 词条是否存在于指定语言（覆盖率测试用）
pub fn has_key(lang: Language, key: Keys) -> bool {
    let map = match lang {
        Language::ZhCn => zh_map(),
        Language::EnUs => en_map(),
    };
    map.contains_key(key.as_str())
}

// ===== 说明区 =====
// 输入：编译期嵌入的 zh-CN.json / en-US.json（扁平点分 key → 文案）
// 输出：t(key) / tr(lang, key) / fill(template, args) / t_count(one, other, n)
// 逻辑步骤：OnceLock 解析两份表 → 当前语言优先 → 缺 key 回退 zh-CN → 仍缺返回 key + warn
// 设计理由（PL038）：词条是数据不是代码；JSON 与既有 base/ui/holidays 一致；
//   build.rs 生成 Keys 枚举，禁止裸字符串 key；编译期嵌入零启动 IO。
// 异常处理：JSON 损坏/重复 key/中英 key 不一致在 build.rs 直接失败；运行期只 warn。
// 关联配置：rs/config/static/i18n/*.json；消费方：accel-app 全部界面与平台文案。

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_cover_both_languages() {
        assert!(!Keys::ALL.is_empty());
        for &key in Keys::ALL {
            assert!(
                has_key(Language::ZhCn, key),
                "zh-CN 缺 key: {}",
                key.as_str()
            );
            assert!(
                has_key(Language::EnUs, key),
                "en-US 缺 key: {}",
                key.as_str()
            );
        }
    }

    #[test]
    fn key_names_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for &key in Keys::ALL {
            assert!(seen.insert(key.as_str()), "重复 key: {}", key.as_str());
        }
    }

    #[test]
    fn missing_key_falls_back_to_chinese_then_key() {
        let mut zh = BTreeMap::new();
        zh.insert("only.zh".to_string(), "中文".to_string());
        let en = BTreeMap::new();
        assert_eq!(resolve(&zh, &en, Language::EnUs, "only.zh"), Some("中文"));
        assert_eq!(resolve(&zh, &en, Language::EnUs, "missing"), None);
    }

    #[test]
    fn fill_replaces_named_placeholders_only() {
        assert_eq!(
            fill("第 {week} 周 · {extra}", &[("week", "49")]),
            "第 49 周 · {extra}"
        );
        assert_eq!(fill("no args", &[]), "no args");
    }

    #[test]
    fn current_language_roundtrip() {
        set_language(Language::EnUs);
        assert_eq!(language(), Language::EnUs);
        set_language(Language::ZhCn);
        assert_eq!(language(), Language::ZhCn);
        assert_eq!(tr(Language::ZhCn, Keys::AppName), "天宫时计");
        assert_eq!(tr(Language::EnUs, Keys::AppName), "AccelWorld");
    }
}
