//! 系统语言检测（PL038）：首次启动读取 Windows UI 语言并映射到首发语言。
//! 纯映射 `map_locale_tag` 可测；非 Windows 编译期回退 en-US（项目只发 Windows）。

use accel_core::types::Language;

/// BCP-47 / 系统标签 → 首发语言：zh-* → zh-CN，en-* → en-US，其他 → en-US
pub fn map_locale_tag(tag: &str) -> Language {
    Language::from_system_tag(tag)
}

/// Windows LANGID 主语言 ID → 首发语言（0x04=中文，0x09=英语，其他回退 en-US）
pub fn map_langid(langid: u16) -> Language {
    match langid & 0x03ff {
        0x04 => Language::ZhCn,
        _ => Language::EnUs,
    }
}

/// 当前系统 UI 语言；检测失败回退 en-US
#[cfg(windows)]
pub fn system_language() -> Language {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    // SAFETY：无参数、无副作用；返回 LANGID
    let langid = unsafe { GetUserDefaultUILanguage() };
    map_langid(langid)
}

/// 非 Windows：无系统检测，回退 en-US（行为无损）
#[cfg(not(windows))]
pub fn system_language() -> Language {
    Language::EnUs
}

// ===== 说明区 =====
// 输入：Windows GetUserDefaultUILanguage（LANGID）或可注入 locale 标签
// 输出：Language（zh-CN / en-US）
// 逻辑步骤：LANGID & 0x3FF 取主语言 ID → 中文/其他；标签路径交给 Language::from_system_tag
// 设计理由：首发只有中英，无需完整 LCID→BCP-47 转换；纯函数单测覆盖 zh-TW/zh-HK/en-*
// 异常处理：检测 API 无失败返回；未知语言回退 en-US
// 关联配置：UserConfig.language；消费方：window::run_with_counter 首次启动

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_tags_map_to_first_release_languages() {
        assert_eq!(map_locale_tag("zh-CN"), Language::ZhCn);
        assert_eq!(map_locale_tag("zh-TW"), Language::ZhCn);
        assert_eq!(map_locale_tag("zh-HK"), Language::ZhCn);
        assert_eq!(map_locale_tag("zh_CN"), Language::ZhCn);
        assert_eq!(map_locale_tag("en-US"), Language::EnUs);
        assert_eq!(map_locale_tag("en-GB"), Language::EnUs);
        assert_eq!(map_locale_tag("ja-JP"), Language::EnUs);
        assert_eq!(map_locale_tag("fr-FR"), Language::EnUs);
        assert_eq!(map_locale_tag(""), Language::EnUs);
    }

    #[test]
    fn langid_primary_language_mapping() {
        // 0x0804=zh-CN，0x0409=en-US，0x0411=ja-JP
        assert_eq!(map_langid(0x0804), Language::ZhCn);
        assert_eq!(map_langid(0x0404), Language::ZhCn);
        assert_eq!(map_langid(0x0409), Language::EnUs);
        assert_eq!(map_langid(0x0411), Language::EnUs);
    }
}
