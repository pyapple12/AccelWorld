//! 字体组合参数表（PL023.37）：按“中文字体 + 数字字体”读取栅格、dy、trim 与盒高。
//! 表在 ui.json `font_profile`；代码只算公式，不写死任何字号数值。

use std::sync::OnceLock;

use accel_core::static_config::Static;
use serde_json::Value;

/// 单档参数：盒高、上下空白、三类字的 dy、拉丁/数字盒高与下空白
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeProfile {
    pub size: f32,
    pub dy_cjk: f32,
    pub dy_latin: f32,
    pub dy_digit: f32,
    pub top: f32,
    pub bottom: f32,
    pub h: f32,
    pub h_latin: f32,
    pub bottom_latin: f32,
    pub h_digit: f32,
    pub bottom_digit: f32,
}

/// 当前激活的字体组合
pub struct Profile {
    grid: f32,
    sizes: Vec<SizeProfile>,
}

impl Profile {
    /// 按字号取档：精确匹配；动态缩放字号取最近档
    pub fn for_size(&self, size: f32) -> SizeProfile {
        if let Some(p) = self.sizes.iter().find(|p| (p.size - size).abs() < 0.01) {
            return *p;
        }
        let mut best = self.sizes[0];
        for p in &self.sizes {
            if (p.size - size).abs() < (best.size - size).abs() {
                best = *p;
            }
        }
        best
    }

    /// 表内全部档位（单测与探针用）
    pub fn sizes(&self) -> &[SizeProfile] {
        &self.sizes
    }

    /// 栅格单位
    pub fn grid(&self) -> f32 {
        self.grid
    }
}

fn read_f32(path: &str) -> f32 {
    match Static::get().ui.pointer(path).and_then(Value::as_f64) {
        Some(v) => v as f32,
        None => panic!("ui.json 缺 font_profile 键: {path}"),
    }
}

fn read_i64(value: &Value, key: &str) -> i64 {
    match value.get(key).and_then(Value::as_i64) {
        Some(v) => v,
        None => panic!("ui.json 缺 font_profile.sizes 键: {key}"),
    }
}

fn build() -> Profile {
    let static_cfg = Static::get();
    let active = match static_cfg
        .ui
        .pointer("/font_profile/active")
        .and_then(Value::as_str)
    {
        Some(v) => v,
        None => panic!("ui.json 缺 font_profile.active"),
    };
    let base = format!("/font_profile/profiles/{active}");
    let grid = read_f32(&format!("{base}/grid"));
    let top_ratio = read_f32(&format!("{base}/top_ratio"));
    let bottom_ratio = read_f32(&format!("{base}/bottom_ratio"));
    let sizes = match static_cfg
        .ui
        .pointer(&format!("{base}/sizes"))
        .and_then(Value::as_object)
    {
        Some(v) => v,
        None => panic!("ui.json 缺 {base}/sizes"),
    };
    let mut list = Vec::with_capacity(sizes.len());
    let step = grid - top_ratio - bottom_ratio;
    for value in sizes.values() {
        let size = read_i64(value, "size") as f32;
        let trim = read_i64(value, "trim_grids") as f32;
        let h = size - step * trim;
        let m_latin = read_i64(value, "latin_ink_grids") as f32 * grid;
        let m_digit = read_i64(value, "digit_ink_grids") as f32 * grid;
        let (h_latin, bottom_latin) = box_from_ink(m_latin, step);
        let (h_digit, bottom_digit) = box_from_ink(m_digit, step);
        list.push(SizeProfile {
            size,
            dy_cjk: read_i64(value, "dy_cjk_grids") as f32 * grid,
            dy_latin: read_i64(value, "dy_latin_grids") as f32 * grid,
            dy_digit: read_i64(value, "dy_digit_grids") as f32 * grid,
            top: top_ratio * trim,
            bottom: bottom_ratio * trim,
            h,
            h_latin,
            bottom_latin,
            h_digit,
            bottom_digit,
        });
    }
    list.sort_by(|a, b| a.size.total_cmp(&b.size));
    Profile { grid, sizes: list }
}

/// 英文/数字盒高：最大墨迹 + 上 0.2 + 下 0.1，按 step（grid/top/bottom 派生，当前 0.5）向上取整；
/// 取整余量按上 floor(pad/2)、下剩余分配（0.1 补下，0.2/0.4 均分，0.3 上 1 下 2）
fn box_from_ink(m: f32, step: f32) -> (f32, f32) {
    let raw = m + 0.2 + 0.1;
    // 参数表按栅格整数推导，raw 理论上正好落在 0.5 倍数；f32 累积误差会让它
    // 略大于边界（如 27.500001），先减 epsilon 再向上取整，避免假进位。
    let h = ((raw / step) - 1e-4).ceil() * step;
    let units = ((h - raw) / 0.1).round().max(0.0) as i32;
    let top_units = units / 2;
    let bottom_units = units - top_units;
    (h, 0.1 + bottom_units as f32 * 0.1)
}

/// 单例入口：首次调用解析表，此后零开销
pub fn get() -> &'static Profile {
    static P: OnceLock<Profile> = OnceLock::new();
    P.get_or_init(build)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_tokens_are_closed() {
        for (size, want_h) in [
            (12.0, 11.5),
            (16.0, 15.5),
            (20.0, 19.5),
            (28.0, 27.5),
            (40.0, 39.0),
        ] {
            let p = get().for_size(size);
            assert_eq!(p.size, size);
            assert!(
                (p.h - want_h).abs() < 1e-5,
                "{size} -> {} want {want_h}",
                p.h
            );
            let n = p.top / 0.2;
            assert!((n - n.round()).abs() < 1e-5, "{size} n={n}");
        }
    }

    #[test]
    fn latin_heights_close() {
        for (size, want) in [
            (12.0, 10.0),
            (16.0, 12.5),
            (20.0, 15.5),
            (28.0, 22.0),
            (40.0, 31.0),
        ] {
            let p = get().for_size(size);
            assert!(
                (p.h_latin - want).abs() < 1e-5,
                "{size} -> {} want {want}",
                p.h_latin
            );
        }
    }

    #[test]
    fn scale_and_profile_sizes_agree() {
        // FIX013.18：scale.* 字号与 font_profile.sizes.*.size 必须同源；
        // profile 额外含 readout_* 档，按 scale 的键逐个核对
        let static_cfg = Static::get();
        let scale = static_cfg
            .ui
            .get("scale")
            .and_then(Value::as_object)
            .expect("ui.json scale");
        let active = static_cfg
            .ui
            .pointer("/font_profile/active")
            .and_then(Value::as_str)
            .expect("font_profile.active");
        let sizes = static_cfg
            .ui
            .pointer(&format!("/font_profile/profiles/{active}/sizes"))
            .and_then(Value::as_object)
            .expect("font_profile.sizes");
        for (key, size) in scale {
            let want = size.as_f64().expect("scale 数值");
            let got = sizes
                .get(key)
                .and_then(|v| v.get("size"))
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            assert_eq!(got, want, "scale.{key} 与 profile.{key}.size 不一致");
        }
    }

    #[test]
    fn readout_sizes_match_layout() {
        // FIX014.14：layout.readout_*（消费方）与 profile.sizes.readout_* 必须同值
        let static_cfg = Static::get();
        let active = static_cfg
            .ui
            .pointer("/font_profile/active")
            .and_then(Value::as_str)
            .expect("font_profile.active");
        let sizes = static_cfg
            .ui
            .pointer(&format!("/font_profile/profiles/{active}/sizes"))
            .and_then(Value::as_object)
            .expect("font_profile.sizes");
        for key in [
            "readout_hero_lg",
            "readout_hero_md",
            "readout_hero_sm",
            "readout_hero_xs",
            "readout_hero_xxs",
            "readout_real_lg",
            "readout_real_md",
            "readout_real_sm",
            "readout_real_xs",
            "readout_real_xxs",
        ] {
            let want = static_cfg
                .ui
                .pointer(&format!("/layout/{key}"))
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            let got = sizes
                .get(key)
                .and_then(|v| v.get("size"))
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            assert_eq!(got, want, "layout.{key} 与 profile.{key}.size 不一致");
        }
    }

    #[test]
    fn cjk_ink_grids_derives_trim() {
        // FIX013.18：cjk_ink_grids 是 trim_grids 的实测来源，必须可反推
        let grid = get().grid();
        let static_cfg = Static::get();
        let active = static_cfg
            .ui
            .pointer("/font_profile/active")
            .and_then(Value::as_str)
            .expect("font_profile.active");
        let sizes = static_cfg
            .ui
            .pointer(&format!("/font_profile/profiles/{active}/sizes"))
            .and_then(Value::as_object)
            .expect("font_profile.sizes");
        for (key, value) in sizes {
            let size = value.get("size").and_then(Value::as_f64).expect("size");
            let cjk = value
                .get("cjk_ink_grids")
                .and_then(Value::as_f64)
                .expect("cjk_ink_grids");
            let trim = value
                .get("trim_grids")
                .and_then(Value::as_f64)
                .expect("trim_grids");
            let derived = (size / grid as f64 - cjk).round();
            assert_eq!(trim, derived, "{key}: trim_grids 与 cjk_ink_grids 不一致");
        }
    }

    #[test]
    fn hero_readout_heights_close() {
        for (size, want_h, want_latin) in [
            (56.0, 54.5, 43.0),
            (48.0, 46.5, 36.5),
            (44.0, 43.0, 34.0),
            (40.0, 39.0, 31.0),
            (36.0, 35.0, 27.5),
        ] {
            let p = get().for_size(size);
            assert_eq!(p.size, size);
            assert!(
                (p.h - want_h).abs() < 1e-5,
                "{size} h {} want {want_h}",
                p.h
            );
            assert!(
                (p.h_latin - want_latin).abs() < 1e-5,
                "{size} h_latin {} want {want_latin}",
                p.h_latin
            );
        }
    }

    #[test]
    fn real_readout_heights_close() {
        for (size, want_h, want_latin) in [
            (36.0, 35.0, 27.5),
            (32.0, 31.5, 24.5),
            (28.0, 27.5, 22.0),
            (24.0, 23.5, 19.0),
        ] {
            let p = get().for_size(size);
            assert_eq!(p.size, size);
            assert!(
                (p.h - want_h).abs() < 1e-5,
                "{size} h {} want {want_h}",
                p.h
            );
            assert!(
                (p.h_latin - want_latin).abs() < 1e-5,
                "{size} h_latin {} want {want_latin}",
                p.h_latin
            );
        }
    }

    #[test]
    fn dynamic_size_uses_nearest() {
        assert_eq!(get().for_size(56.3).size, 56.0);
        assert_eq!(get().for_size(70.0).size, 56.0);
    }
}

// ===== src/font_profile.rs 说明区 =====
// 输入：ui.json `font_profile`（active + profiles[combo]）
// 输出：按字号查到 SizeProfile（CJK h/top/bottom；Latin h_latin/bottom_latin；Digit h_digit/bottom_digit；dy）
// 逻辑步骤：读 active 组合 → grid/top_ratio/bottom_ratio → 遍历 sizes →
//   CJK：h = size − (grid − top_ratio − bottom_ratio) × trim_grids；
//   Latin/Digit：raw = m + 0.2 + 0.1，h = ceil(raw / step) × step，pad 按 0.1 单位分配
// 设计理由（PL023.37 / 2026-11-21）：数值只进表；英文/数字共用公式，中文保持 trim 缩放与 dy
// 异常处理：缺键/错型 panic（构建产物损坏级），不回退错表
// 关联配置：ui.json font_profile；消费方：text_metrics / text_ink
