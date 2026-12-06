//! 倒计时展示运算：剩余时间拆解（输入解析已迁 core::countdown_input，PATCH001）。
//! 纯函数零面板依赖。

use chrono::{NaiveDateTime, TimeDelta};

/// 剩余时间拆解（PL038）：已到点/过期 → (0, "00:00:00", true)；否则 (天, "HH:MM:SS", false)
pub fn remaining_parts(target: NaiveDateTime, now: NaiveDateTime) -> (i64, String, bool) {
    let remaining = target - now;
    if remaining <= TimeDelta::zero() {
        return (0, "00:00:00".to_string(), true);
    }
    let days = remaining.num_days();
    let secs = remaining.num_seconds() % 86_400;
    let (hours, rest) = (secs / 3600, secs % 3600);
    let (minutes, seconds) = (rest / 60, rest % 60);
    (days, format!("{hours:02}:{minutes:02}:{seconds:02}"), false)
}

/// 剩余时间拆解（Python format_remaining 对等）：
/// 已到点/过期 → ("已到达", true)（PL016.11 文字冗余）；否则 ("X天 HH:MM:SS", false)
pub fn format_remaining(target: NaiveDateTime, now: NaiveDateTime) -> (String, bool) {
    let (days, time, ended) = remaining_parts(target, now);
    if ended {
        return ("已到达".to_string(), true);
    }
    (format!("{days:02}天 {time}"), false)
}

// ===== src/tools/countdown.rs 说明区 =====
// 输入：目标时刻与当前时刻；输出：(展示文本, 结束态)
// 逻辑步骤：timedelta 拆天/时/分/秒；到点或过期返回「已到达」
// 设计理由（PATCH001）：输入语法（年/年月/年月日/月日/时分）已收归
//   core::countdown_input，本文件只保留展示拆解，职责单一
// 异常处理：无 panic 面；非法输入不进入本函数（调用方先解析）
// 关联配置：无（纯函数）；消费方：pages/countdown.rs
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn remaining_format_and_end_state() {
        // Python 用例语义：正常拆解 + 到点/过期结束态
        let now = NaiveDate::from_ymd_opt(2026, 10, 17)
            .expect("日期合法")
            .and_hms_opt(12, 0, 0)
            .expect("时刻合法");
        let target = NaiveDate::from_ymd_opt(2026, 10, 18)
            .expect("日期合法")
            .and_hms_opt(13, 30, 5)
            .expect("时刻合法");
        let (text, ended) = format_remaining(target, now);
        assert_eq!(text, "01天 01:30:05");
        assert!(!ended);
        // 已到点（PL016.11：文字态替代红色 00:00——非颜色冗余）
        let (text, ended) = format_remaining(now, now);
        assert_eq!(text, "已到达");
        assert!(ended);
        // 过期
        let past = now - TimeDelta::hours(2);
        let (text, ended) = format_remaining(past, now);
        assert_eq!(text, "已到达");
        assert!(ended);
    }
}
