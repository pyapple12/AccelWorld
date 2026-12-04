//! 倒计时输入语法解析（PATCH001：自 app tools/countdown 迁入 core）
//! 目标文本解析（年 / 年月 / 年月日 / 月日 / 完整时刻）——纯函数，输入语法单源。

use chrono::{Datelike, NaiveDate, NaiveDateTime};

/// 目标文本解析（盒模型倒计时输入）：
/// "YYYY" / "YYYY-M" / "YYYY-M-D" / "M-D" / "YYYY-M-D HH:MM[:SS]"
/// 纯日期补 00:00；M-D 取下一次发生；非法返回 None
pub fn parse_target_text(text: &str, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut tokens = text.split_whitespace();
    let date_text = tokens.next()?;
    let time_text = tokens.next();
    if tokens.next().is_some() {
        return None;
    }

    let date_parts: Vec<&str> = date_text.split('-').collect();
    if date_parts.is_empty() || date_parts.len() > 3 {
        return None;
    }
    let nums: Vec<u32> = date_parts
        .iter()
        .map(|p| p.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;

    let (year, month, day) = match (nums.len(), time_text.is_some()) {
        (1, false) if date_parts[0].len() == 4 => (nums[0], 1, 1),
        (2, false) if date_parts[0].len() == 4 => (nums[0], nums[1], 1),
        (2, false) => {
            let year = next_occurrence_year(now, nums[0], nums[1])?;
            (year, nums[0], nums[1])
        }
        (3, _) if date_parts[0].len() == 4 => (nums[0], nums[1], nums[2]),
        _ => return None,
    };
    if !(1..=9999).contains(&year) {
        return None;
    }
    let date = NaiveDate::from_ymd_opt(year as i32, month, day)?;
    let (hour, minute, second) = match time_text {
        Some(t) => parse_time(t)?,
        None => (0, 0, 0),
    };
    date.and_hms_opt(hour, minute, second)
}

/// "HH:MM" / "HH:MM:SS"（1–2 位时分秒）→ (时, 分, 秒)
fn parse_time(text: &str) -> Option<(u32, u32, u32)> {
    let parts: Vec<&str> = text.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let hour = parts[0].parse::<u32>().ok()?;
    let minute = parts[1].parse::<u32>().ok()?;
    let second = parts
        .get(2)
        .map(|s| s.parse::<u32>().ok())
        .unwrap_or(Some(0))?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some((hour, minute, second))
}

/// 不带年的 M-D：取下一次该日期（今年已过则明年；2-29 找下一个闰年）
/// 扫描 0..=8 年：闰年最大间隔为 8（如 2096→2104，2100 非闰），再远必无解
fn next_occurrence_year(now: NaiveDateTime, month: u32, day: u32) -> Option<u32> {
    let start = now.year().max(1) as u32;
    for offset in 0..=8 {
        let year = start + offset;
        if let Some(date) = NaiveDate::from_ymd_opt(year as i32, month, day)
            && let Some(at) = date.and_hms_opt(0, 0, 0)
            && at > now
        {
            return Some(year);
        }
    }
    None
}

// ===== src/countdown_input.rs 说明区 =====
// 输入：用户输入文本 + 当前本地时刻；输出：解析后的目标时刻 Option
// 逻辑步骤：拆日期段（年/年月/年月日/月日）→ 月日无年取下一次 → 校验月日
//   → 纯日期补 00:00；带时间解析 HH:MM[:SS]
// 设计理由：PATCH001 把输入语法从 app 收回 core——前端只做展示与即时提示，
//   存储语法由 settings::parse_date_text 单源（两者用途不同，互不替代）
// 异常处理：非法格式/越界值/非法月日 parse 失败返 None，不 panic
// 关联配置：无（纯函数）；消费方：pages/countdown、interface 测试
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_day_searches_across_century() {
        // FIX015 观察项：2096-03-01 之后下一个 2-29 是 2104（2100 非闰年）
        let now = NaiveDate::from_ymd_opt(2096, 3, 1)
            .expect("日期合法")
            .and_hms_opt(0, 0, 0)
            .expect("时刻合法");
        assert_eq!(
            parse_target_text("2-29", now)
                .expect("跨世纪闰日应解析")
                .to_string(),
            "2104-02-29 00:00:00"
        );
    }

    #[test]
    fn parse_partial_formats() {
        let now = NaiveDate::from_ymd_opt(2026, 11, 14)
            .expect("日期合法")
            .and_hms_opt(12, 0, 0)
            .expect("时刻合法");
        assert_eq!(
            parse_target_text("2027", now)
                .expect("年应解析")
                .to_string(),
            "2027-01-01 00:00:00"
        );
        assert_eq!(
            parse_target_text("2027-2", now)
                .expect("年月应解析")
                .to_string(),
            "2027-02-01 00:00:00"
        );
        assert_eq!(
            parse_target_text("2027-2-3", now)
                .expect("年月日应解析")
                .to_string(),
            "2027-02-03 00:00:00"
        );
        // M-D：今年已过 → 明年
        assert_eq!(
            parse_target_text("3-3", now)
                .expect("月日应解析")
                .to_string(),
            "2027-03-03 00:00:00"
        );
        // M-D：今年未过 → 今年
        assert_eq!(
            parse_target_text("12-1", now)
                .expect("月日应解析")
                .to_string(),
            "2026-12-01 00:00:00"
        );
        // 完整格式保留时分
        assert_eq!(
            parse_target_text("2027-2-6 8:30", now)
                .expect("完整时刻应解析")
                .to_string(),
            "2027-02-06 08:30:00"
        );
        assert!(parse_target_text("2027-13", now).is_none());
        assert!(parse_target_text("2027-2-30", now).is_none());
        assert!(parse_target_text("2-30", now).is_none());
        assert!(parse_target_text("", now).is_none());
    }
}
