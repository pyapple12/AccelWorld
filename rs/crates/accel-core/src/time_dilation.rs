//! 时间膨胀核心（modules/time_dilation.py 的 Rust 对等物）
//! 倍率域校验/加速时间推进/整数日长口径/tick 联动/剩余小时——公式与 Python 逐行对齐

use std::path::PathBuf;
use std::sync::Mutex;

use chrono::{DateTime, Datelike, Local, Timelike};
use thiserror::Error;

use crate::chinese_calendar::{
    SHICHEN_PLACEHOLDER, get_chinese_date, get_lunar_bundle_full, shichen_name,
};
use crate::static_config::Static;
use crate::types::{LunarParts, TimeInfo};

/// 倍率域校验错误（Python ValueError 对等；文案经 {:?} 浮点格式化对齐 str(float)）
#[derive(Debug, Error, PartialEq)]
pub enum RateError {
    #[error("时间膨胀倍率必须大于或等于{min:?}！")]
    BelowMin { min: f64 },
    #[error("时间膨胀倍率必须小于或等于{max:?}！")]
    AboveMax { max: f64 },
    #[error("时间膨胀倍率必须是整数！")]
    NotInteger,
}

/// 倍率域校验 + 整数日长派生（new / set_rate 共用）
fn validate_rate(rate: f64) -> Result<(f64, i64), RateError> {
    let base = Static::get();
    let min = base.base_f64("rate_min");
    let max = base.base_f64("rate_max");
    if !rate.is_finite() || rate < min {
        return Err(RateError::BelowMin { min });
    }
    if rate > max {
        return Err(RateError::AboveMax { max });
    }
    // PL020：倍率只接受整数档（1×..365×），小数视为非法；持久化旧值由装载侧四舍五入
    if (rate - rate.round()).abs() > 1e-9 {
        return Err(RateError::NotInteger);
    }
    // A005 #29：日长下钳 1——rem_euclid(day_hours) 在 day_hours=0 时会 panic
    //（rate_min 被误配到 <1/24 的域外情形，属 token 表损坏的防御路径）
    let day_hours = ((24.0 * rate) as i64).max(1);
    Ok((rate, day_hours))
}

// 日期缓存键：展示数据按日复用，绝不进每秒 tick
type DateKey = (i32, u32, u32);

/// 当日展示缓存：(日期键, 中文日期, 农历串, 农历 parts, 宜, 忌, 节气, 节日)
type DayCacheEntry = (
    DateKey,
    String,
    String,
    LunarParts,
    Vec<String>,
    Vec<String>,
    String,
    String,
);

/// 时间膨胀核心（Python AcceleratedWorld 镜像）
/// 时间全参数化注入（PL011 层面无 Clock 依赖，可测性优先）；
/// 农历/中文日期按日缓存；时辰不入缓存，每次按调用时刻重建（FIX013.23）
#[derive(Debug)]
pub struct TimeDilation {
    rate: f64,
    /// 整数日长 int(24×rate)——钟面回绕模数与日长显示同口径（FIX003.4）
    day_hours: i64,
    /// 当日缓存：日期键 / 中文日期 / 农历模板 / LunarParts / 宜 / 忌 / 节气 / 节日
    /// —— 一天只算一次并落盘
    day_cache: Mutex<Option<DayCacheEntry>>,
    /// 日缓存文件路径（生产读 base.lunar_cache；测试可注入）
    day_cache_path: PathBuf,
}

impl PartialEq for TimeDilation {
    // 等值语义：仅业务字段（rate/day_hours）；秒级缓存是透明性能状态不参与比较
    fn eq(&self, other: &Self) -> bool {
        self.rate == other.rate && self.day_hours == other.day_hours
    }
}

impl TimeDilation {
    /// 构造并校验倍率域：[rate_min, rate_max]（默认值经 with_default_rate）
    pub fn new(rate: f64) -> Result<Self, RateError> {
        let (rate, day_hours) = validate_rate(rate)?;
        Ok(TimeDilation {
            rate,
            day_hours,
            day_cache: Mutex::new(None),
            day_cache_path: crate::day_cache::default_path(),
        })
    }

    /// 注入日缓存路径构造（测试隔离；生产用 new）
    pub fn with_cache_path(rate: f64, path: PathBuf) -> Result<Self, RateError> {
        let (rate, day_hours) = validate_rate(rate)?;
        Ok(TimeDilation {
            rate,
            day_hours,
            day_cache: Mutex::new(None),
            day_cache_path: path,
        })
    }

    /// 原地改倍率（滑杆拖动轻量路径）：保留日缓存，不整体替换对象
    pub fn set_rate(&mut self, rate: f64) -> Result<(), RateError> {
        let (rate, day_hours) = validate_rate(rate)?;
        self.rate = rate;
        self.day_hours = day_hours;
        Ok(())
    }

    /// 默认倍率构造（base.default_rate 单源）
    pub fn with_default_rate() -> Self {
        Self::new(Static::get().base_f64("default_rate")).expect("default_rate 必在倍率域内")
    }

    /// 当前倍率
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// 整数日长（Python custom_hours_per_day 对等；仅测试锚定）
    #[cfg(test)]
    pub fn day_hours(&self) -> i64 {
        self.day_hours
    }

    /// 刷新周期毫秒：基础 tick 与加速秒周期（1000/rate）取小，下钳 1
    /// （T001.1：加速秒边界不被 tick 周期错过）
    pub fn tick_interval_ms(&self) -> i64 {
        let base_tick_ms = Static::get().base_i64("clock_tick_ms");
        let accelerated_second_ms = (1000.0 / self.rate) as i64;
        std::cmp::max(1, std::cmp::min(base_tick_ms, accelerated_second_ms))
    }

    /// 加速时间信息快照（Python get_custom_time 全域对等：时间公式 + 农历秒级缓存）
    /// 输入注入时刻 now（本地墙钟）；公式逐行对齐：
    /// total = 墙钟秒（微秒并入小数）→ custom_total = total×rate →
    /// 时= floor(custom_total/3600) mod day_hours、分秒各自取模取整 →
    /// 剩余 = max(0, day_hours×3600 − custom_total)/3600
    pub fn time_info(&self, now: DateTime<Local>) -> TimeInfo {
        // PL020：展示数据按日缓存并落盘；tick 每秒只做时间算术。
        // 宜忌由 lunar-rust 克隆大表生成，绝不能进每秒路径；同一天反复启动也只算一次。
        let day_key: DateKey = (now.year(), now.month(), now.day());
        let (
            chinese_date,
            lunar_info,
            lunar_parts,
            lunar_yi,
            lunar_ji,
            lunar_jieqi,
            lunar_festival,
        ) = {
            let mut cache = self.day_cache.lock().expect("day 缓存锁中毒");
            match &*cache {
                Some((key, cd, li, parts, yi, ji, jq, fe)) if *key == day_key => (
                    cd.clone(),
                    li.clone(),
                    parts.clone(),
                    yi.clone(),
                    ji.clone(),
                    jq.clone(),
                    fe.clone(),
                ),
                _ => {
                    let from_disk = crate::day_cache::load(
                        &self.day_cache_path,
                        day_key.0,
                        day_key.1,
                        day_key.2,
                    );
                    let (cd, li, parts, yi, ji, jq, fe) = match from_disk {
                        Some(r) => (
                            r.chinese_date,
                            r.lunar_info,
                            r.lunar_parts,
                            r.yi,
                            r.ji,
                            r.jieqi,
                            r.festival,
                        ),
                        None => {
                            let cd = get_chinese_date(now);
                            let bundle = get_lunar_bundle_full(now);
                            // 日缓存只存日期稳定部分：把当前时辰替换为占位符，
                            // 每次 time_info 再按墙钟小时替换（PL020 时辰冻结修复）
                            let template = bundle.text.replacen(
                                shichen_name(now.hour()),
                                SHICHEN_PLACEHOLDER,
                                1,
                            );
                            crate::day_cache::save(
                                &self.day_cache_path,
                                &crate::day_cache::DayCache {
                                    version: crate::day_cache::CACHE_VERSION,
                                    date: format!(
                                        "{:04}-{:02}-{:02}",
                                        day_key.0, day_key.1, day_key.2
                                    ),
                                    chinese_date: cd.clone(),
                                    lunar_info: template.clone(),
                                    lunar_parts: bundle.parts.clone(),
                                    yi: bundle.yi.clone(),
                                    ji: bundle.ji.clone(),
                                    jieqi: bundle.jieqi.clone(),
                                    festival: bundle.festival.clone(),
                                },
                            );
                            (
                                cd,
                                template,
                                bundle.parts,
                                bundle.yi,
                                bundle.ji,
                                bundle.jieqi,
                                bundle.festival,
                            )
                        }
                    };
                    *cache = Some((
                        day_key,
                        cd.clone(),
                        li.clone(),
                        parts.clone(),
                        yi.clone(),
                        ji.clone(),
                        jq.clone(),
                        fe.clone(),
                    ));
                    (cd, li, parts, yi, ji, jq, fe)
                }
            }
        };

        let micro = now.nanosecond() / 1_000;
        let total_seconds =
            (now.hour() as i64 * 3600 + now.minute() as i64 * 60 + now.second() as i64) as f64
                + micro as f64 / 1e6;
        let custom_total_seconds = total_seconds * self.rate;
        let custom_hour =
            ((custom_total_seconds / 3600.0).floor() as i64).rem_euclid(self.day_hours);
        let custom_minute = (((custom_total_seconds % 3600.0) / 60.0).floor()) as i64;
        let custom_second = (custom_total_seconds % 60.0).floor() as i64;
        let custom_time = format!("{custom_hour:02}:{custom_minute:02}:{custom_second:02}");
        let remaining_seconds = ((self.day_hours * 3600) as f64 - custom_total_seconds).max(0.0);
        let shichen = shichen_name(now.hour());
        let lunar_info = lunar_info.replace(SHICHEN_PLACEHOLDER, shichen);
        TimeInfo {
            standard_datetime: now.format("%Y-%m-%d %H:%M:%S").to_string(),
            custom_time,
            chinese_date,
            lunar_info,
            lunar_parts,
            lunar_shichen: shichen.to_string(),
            lunar_yi,
            lunar_ji,
            lunar_jieqi,
            lunar_festival,
            dilation_percentage: self.rate * 100.0,
            expanded_hours_per_day: self.day_hours as f64,
            remaining_hours: remaining_seconds / 3600.0,
            day_hours: self.day_hours,
            tick_ms: self.tick_interval_ms(),
        }
    }
}

// ===== src/time_dilation.rs 说明区 =====
// 输入：倍率 f64（构造期校验）+ 注入时刻 DateTime<Local>
// 输出：TimeInfo 快照 / tick 周期 / RateError（文案与 Python 逐字符对齐）
// 逻辑步骤：倍率域校验（min/max 来自 base.json）→ day_hours = int(24×rate) →
//   墙钟总秒（微秒并入）× rate → 时分秒取整分解（时按 day_hours 回绕）→ 剩余钳 0
// 设计理由：与 Python 版同为无状态纯计算（CLI/GUI/测试共用）；浮点表达式树保持
//   与 Python 同序（int+float 混算 → f64 同 IEEE 结果，夹具断言位级一致）；
//   {:?} 格式化浮点 = Python str(float)（1.0 → "1.0"），错误文案可逐字符 parity；
//   rem_euclid 与 Python % 在正模数下同语义（day_hours 恒正）
// 异常处理：域外倍率返 RateError（Python ValueError 对等，不 panic）；
//   default_rate 越界属 token 表损坏，expect 快速失败
// 已知偏移：农历缓存自 TimeDilation 内部承接（Python _lunar_cache 同构，PL012 落地）；
//   FIX013.23 起缓存存 `{时辰}` 模板，time_info 每次替换为当前时辰，set_rate 原地保留缓存
// 关联配置：rate_min/rate_max/default_rate/clock_tick_ms（base.json）、lunar_cache
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone};

    fn local_of(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32, micro: u32) -> DateTime<Local> {
        let naive = NaiveDate::from_ymd_opt(y, m, d)
            .expect("日期合法")
            .and_hms_micro_opt(h, mi, s, micro)
            .expect("时刻合法");
        Local
            .from_local_datetime(&naive)
            .single()
            .expect("夹具时刻在本地时区应无歧义")
    }

    #[test]
    fn rate_domain_validation() {
        // 边界内接受/边界值接受/越界拒绝（含文案）
        assert!(TimeDilation::new(1.0).is_ok());
        assert!(TimeDilation::new(20.0).is_ok());
        assert!(TimeDilation::new(365.0).is_ok());
        assert_eq!(
            TimeDilation::new(0.9),
            Err(RateError::BelowMin { min: 1.0 })
        );
        assert_eq!(
            TimeDilation::new(365.1),
            Err(RateError::AboveMax { max: 365.0 })
        );
        // PL020：整数档，小数倍率拒绝
        assert_eq!(TimeDilation::new(1.5), Err(RateError::NotInteger));
        assert_eq!(TimeDilation::new(7.2), Err(RateError::NotInteger));
        assert_eq!(
            TimeDilation::new(0.0).unwrap_err().to_string(),
            "时间膨胀倍率必须大于或等于1.0！"
        );
        assert_eq!(
            TimeDilation::new(366.0).unwrap_err().to_string(),
            "时间膨胀倍率必须小于或等于365.0！"
        );
    }

    #[test]
    fn integer_day_hours_dual_gauge() {
        // PL020：整数倍率下日长恒为 24×rate
        assert_eq!(TimeDilation::new(1.0).unwrap().day_hours(), 24);
        assert_eq!(TimeDilation::new(2.0).unwrap().day_hours(), 48);
        assert_eq!(TimeDilation::new(20.0).unwrap().day_hours(), 480);
    }

    #[test]
    fn tick_follows_rate() {
        // tick = min(clock_tick_ms=100, int(1000/rate))：低速钳 100、高速 50
        assert_eq!(TimeDilation::new(1.0).unwrap().tick_interval_ms(), 100);
        assert_eq!(TimeDilation::new(2.0).unwrap().tick_interval_ms(), 100);
        assert_eq!(TimeDilation::new(10.0).unwrap().tick_interval_ms(), 100);
        assert_eq!(TimeDilation::new(20.0).unwrap().tick_interval_ms(), 50);
    }

    #[test]
    fn wraparound_at_rate_2_late_night() {
        // rate=2 深夜：23:00 → 46:00:00，剩余 2h（整数档回归锚点）
        let (path, _guard) = temp_cache("wrap2");
        let td = TimeDilation::with_cache_path(2.0, path).unwrap();
        let info = td.time_info(local_of(2026, 9, 23, 23, 0, 0, 0));
        assert_eq!(info.custom_time, "46:00:00");
        assert_eq!(info.day_hours, 48);
        assert_eq!(info.expanded_hours_per_day, 48.0);
        assert_eq!(info.dilation_percentage, 200.0);
        assert_eq!(info.remaining_hours, 2.0);
        assert_eq!(info.standard_datetime, "2026-09-23 23:00:00");
    }

    #[test]
    fn high_rate_hours_exceed_day_wrap() {
        // rate=20 午间：小时远超 24 且按 480 回绕（12:34:56 → 251 时段）
        let (path, _guard) = temp_cache("wrap20");
        let td = TimeDilation::with_cache_path(20.0, path).unwrap();
        let info = td.time_info(local_of(2026, 6, 15, 12, 34, 56, 123456));
        assert_eq!(info.custom_time, "251:38:42");
        assert_eq!(info.tick_ms, 50);
    }

    #[test]
    fn default_rate_from_token() {
        // 默认倍率单源：base.default_rate = 2.0
        let td = TimeDilation::with_default_rate();
        assert_eq!(td.rate(), 2.0);
        assert_eq!(td.day_hours(), 48);
    }

    /// 测试沙箱（RAII：drop 即整目录清理；FIX016.30）
    struct TempDir(PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn temp_cache(tag: &str) -> (PathBuf, TempDir) {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.temp/time_dilation")
            .join(format!("{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("创建 .temp 测试目录");
        let path = dir.join("cache.json");
        (path, TempDir(dir))
    }

    #[test]
    fn shichen_updates_across_hours_same_day() {
        // FIX013.23：日缓存只存日期稳定部分，时辰按调用时刻替换
        let (path, _guard) = temp_cache("shichen");
        let td = TimeDilation::with_cache_path(2.0, path.clone()).unwrap();
        let morning = td.time_info(local_of(2026, 9, 23, 9, 0, 0, 0));
        assert_eq!(morning.lunar_shichen, "巳时");
        assert!(
            morning.lunar_info.contains("巳时"),
            "{}",
            morning.lunar_info
        );
        // 新对象从磁盘读同一日模板，13 点必须得到未时而不是缓存里的巳时
        let td2 = TimeDilation::with_cache_path(2.0, path.clone()).unwrap();
        let afternoon = td2.time_info(local_of(2026, 9, 23, 13, 0, 0, 0));
        assert_eq!(afternoon.lunar_shichen, "未时");
        assert!(
            afternoon.lunar_info.contains("未时"),
            "{}",
            afternoon.lunar_info
        );
        assert!(!afternoon.lunar_info.contains("巳时"), "时辰不得冻结在缓存");
    }

    #[test]
    fn set_rate_keeps_day_cache() {
        // FIX013.23：原地改倍率保留日缓存，不整体重建
        let (path, _guard) = temp_cache("set_rate");
        let mut td = TimeDilation::with_cache_path(2.0, path.clone()).unwrap();
        let _ = td.time_info(local_of(2026, 9, 23, 9, 0, 0, 0));
        assert!(td.day_cache.lock().unwrap().is_some());
        assert!(td.set_rate(3.0).is_ok());
        assert_eq!(td.rate(), 3.0);
        assert_eq!(td.day_hours(), 72);
        assert!(td.day_cache.lock().unwrap().is_some(), "缓存应保留");
        assert!(td.set_rate(3.5).is_err(), "非整数仍拒绝");
    }

    #[test]
    fn cache_write_failure_does_not_break_time_info() {
        // 只读/异常路径：写失败只告警，时间信息仍可计算
        let (path, _guard) = temp_cache("ro_parent");
        std::fs::write(&path, b"not a dir").expect("写占位文件");
        let bad = path.join("child.json");
        let td = TimeDilation::with_cache_path(2.0, bad).unwrap();
        let info = td.time_info(local_of(2026, 9, 23, 9, 0, 0, 0));
        assert_eq!(info.lunar_shichen, "巳时");
    }
}
