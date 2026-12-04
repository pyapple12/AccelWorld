//! 闹钟展示文案（ui/tools/alarm_text.py 的 Rust 对等物）
//! 铃声文件名文案单一来源——纯函数（重复规则已由 8 圆按钮直显）

/// 铃声文件名文案：📁 前缀 + basename 截断 15 字符（Python format_sound_button_name 对等）
/// FIX006.14 裁决（保留理由）：当前 UI 无铃声选择器故生产零调用；自定义铃声**播放**路径
/// 已接线（`bus::play_alarm_sound`，扩展名白名单），本函数为 PL014 铃声按钮显示对等物，
/// 随选择器落地即接线——保留并就地登记（非漏删）
pub fn format_sound_button_name(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let cut: String = base.chars().take(15).collect();
    format!("📁 {cut}")
}

// ===== src/tools/alarm_text.rs 说明区 =====
// 输入：铃声路径；输出：文件名展示文案（纯函数）
// 逻辑步骤：basename 取尾段 → 截 15 字符 → 📁 前缀
// 设计理由：文案规则单一来源（Python PL001.07 同因）；FIX006.14 保留待铃声选择器
// 异常处理：空路径返回「📁 」占位，不 panic
// 关联配置：无（纯函数）；消费方：暂无（选择器落地后 pages/alarm.rs）
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_button_name_cases() {
        // Python 用例移植：短路径 basename + 长名截 15 字符
        assert_eq!(format_sound_button_name("C:/music/wake.wav"), "📁 wake.wav");
        let long = format!("a{}.wav", "a".repeat(20));
        assert_eq!(
            format_sound_button_name(&long),
            format!("📁 {}", "a".repeat(15))
        );
    }
}
