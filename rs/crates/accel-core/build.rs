//! 词条键生成（PL038）：从 zh-CN.json 生成 `Keys` 枚举，并校验两份词条表。
//! 构建期检测重复 key / 非字符串值 / 中英 key 集合不一致；生成失败即编译失败。

use std::collections::BTreeMap;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// 扫描 JSON 原文的顶层 key（serde_json 会静默吞重复 key，必须原始文本检测）
fn scan_top_level_keys(raw: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0usize;
    let mut pending: Option<(usize, usize)> = None;
    let bytes: Vec<char> = raw.chars().collect();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
                if depth == 1 {
                    pending = Some((start, i));
                }
            }
        } else {
            match ch {
                '"' => {
                    in_string = true;
                    start = i + 1;
                }
                '{' | '[' => depth += 1,
                '}' | ']' => depth = depth.saturating_sub(1),
                ':' if depth == 1 => {
                    if let Some((s, e)) = pending.take() {
                        keys.push(bytes[s..e].iter().collect());
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    keys
}

/// key → 枚举变体名（点分/下划线小写 → CamelCase；数字段直接拼接）
fn variant_name(key: &str) -> String {
    let mut out = String::new();
    for part in key.split(['.', '_']) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn main() {
    let zh_path = Path::new("../../config/static/i18n/zh-CN.json");
    let en_path = Path::new("../../config/static/i18n/en-US.json");
    println!("cargo:rerun-if-changed={}", zh_path.display());
    println!("cargo:rerun-if-changed={}", en_path.display());

    let zh_raw = fs::read_to_string(zh_path).expect("读取 zh-CN.json 失败");
    let en_raw = fs::read_to_string(en_path).expect("读取 en-US.json 失败");

    let raw_keys = scan_top_level_keys(&zh_raw);
    let mut seen = HashSet::new();
    for key in &raw_keys {
        if !seen.insert(key.clone()) {
            panic!("zh-CN.json 重复 key: {key}");
        }
    }
    let en_raw_keys = scan_top_level_keys(&en_raw);
    let mut en_seen = HashSet::new();
    for key in &en_raw_keys {
        if !en_seen.insert(key.clone()) {
            panic!("en-US.json 重复 key: {key}");
        }
    }

    let zh: BTreeMap<String, String> =
        serde_json::from_str(&zh_raw).expect("zh-CN.json 解析失败（必须为扁平 string→string）");
    let en: BTreeMap<String, String> =
        serde_json::from_str(&en_raw).expect("en-US.json 解析失败（必须为扁平 string→string）");

    let zh_set: HashSet<&String> = zh.keys().collect();
    let en_set: HashSet<&String> = en.keys().collect();
    if zh_set != en_set {
        let mut missing_en: Vec<&String> = zh_set.difference(&en_set).copied().collect();
        let mut missing_zh: Vec<&String> = en_set.difference(&zh_set).copied().collect();
        missing_en.sort();
        missing_zh.sort();
        panic!("中英词条 key 不一致；en-US 缺少 {missing_en:?}；zh-CN 缺少 {missing_zh:?}");
    }
    if raw_keys.len() != zh.len() {
        panic!(
            "zh-CN.json 顶层 key 扫描数 {} 与解析数 {} 不一致（疑似重复/嵌套）",
            raw_keys.len(),
            zh.len()
        );
    }
    if en_raw_keys.len() != en.len() {
        panic!(
            "en-US.json 顶层 key 扫描数 {} 与解析数 {} 不一致（疑似重复/嵌套）",
            en_raw_keys.len(),
            en.len()
        );
    }

    let mut names = HashSet::new();
    let mut out = String::new();
    out.push_str("/// 词条键（由 accel-core/build.rs 从 zh-CN.json 生成，禁止手改）\n");
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n");
    out.push_str("pub enum Keys {\n");
    for key in &raw_keys {
        let name = variant_name(key);
        if !names.insert(name.clone()) {
            panic!("词条 key 生成变体名冲突: {key} → {name}");
        }
        out.push_str(&format!("    /// {key}\n    {name},\n"));
    }
    out.push_str("}\n\nimpl Keys {\n");
    out.push_str("    /// key 的 JSON 字符串形态\n    pub fn as_str(self) -> &'static str {\n        match self {\n");
    for key in &raw_keys {
        out.push_str(&format!(
            "            Keys::{} => \"{}\",\n",
            variant_name(key),
            key
        ));
    }
    out.push_str("        }\n    }\n\n");
    out.push_str("    /// 全部 key（覆盖率测试用）\n    pub const ALL: &'static [Keys] = &[\n");
    for key in &raw_keys {
        out.push_str(&format!("        Keys::{},\n", variant_name(key)));
    }
    out.push_str("    ];\n}\n");

    let out_dir = std::env::var("OUT_DIR").expect("缺少 OUT_DIR");
    fs::write(Path::new(&out_dir).join("i18n_keys.rs"), out).expect("写 i18n_keys.rs 失败");
}

// ===== build.rs 说明区 =====
// 输入：config/static/i18n/zh-CN.json + en-US.json（扁平 string→string）
// 输出：OUT_DIR/i18n_keys.rs（Keys 枚举 + as_str + ALL）
// 逻辑步骤：原始文本扫描顶层 key（重复检测）→ serde_json 解析 → 中英 key 集合比对
//   → CamelCase 变体名（含下划线分段）→ 写生成文件
// 设计理由（PL038）：key 是编译期契约，禁止裸字符串；serde_json 静默吞重复 key，
//   因此必须先用原文扫描；中英不一致在构建期失败，避免运行期静默缺译
// 异常处理：读取/解析/重复/不一致/变体名冲突全部 panic（构建失败，信息含具体 key）
// 关联配置：config/static/i18n/*.json；消费方：accel-core/src/i18n.rs
