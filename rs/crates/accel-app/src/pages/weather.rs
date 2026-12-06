//! 天气页（PL029/PL032）：取消整页滚动；天气城市跟随世界页 hero，无城市下拉/刷新。
//! 第一块三列（城市/温度/图标）、三列指标、24 小时折线（3 小时标注）、七日范围条。

use crate::i18n::{Keys, t};
use crate::widgets::text_ink::{self, InkKind};
use crate::widgets::{digits, icons};
use accel_core::data::weather_codes::{self, WeatherKind};
use accel_core::types::{HourlyPoint, Language};

/// 天气码 → 现象矢量图标（PATCH001：现象类别由 core `kind` 单源，app 只映射图标）
pub fn icon_for_code(code: i64) -> icons::Icon {
    match accel_core::data::weather_codes::kind(code) {
        WeatherKind::Clear => icons::Icon::Sun,
        WeatherKind::Cloud => icons::Icon::Cloud,
        WeatherKind::Fog => icons::Icon::Fog,
        WeatherKind::Rain => icons::Icon::Rain,
        WeatherKind::Snow => icons::Icon::Snow,
        WeatherKind::Storm => icons::Icon::Storm,
    }
}

impl crate::pages::Page for crate::pages::WeatherPage {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut crate::bus::UiState, _bus: &crate::bus::Bus) {
        let ink = crate::theme::ink();
        let city = state.current_weather_city().to_string();
        // 加载期 0.72 透明度，结束后 160ms 淡入（减少动效直取）
        let loading = state.weather_loading.contains(&city);
        let fade = if crate::theme::reduce_motion(ui.ctx()) {
            1.0
        } else {
            let fade_s = crate::theme::motion_ms("weather_fade_ms").max(1.0) / 1000.0;
            ui.ctx()
                .animate_bool_with_time(egui::Id::unique("weather_fade"), !loading, fade_s)
        };
        ui.set_opacity(0.72 + 0.28 * fade);

        let data = state.weather.get(&city).cloned();
        let city_en = city_english_name(state, &city);

        let block_gap = crate::theme::layout_f32("page_box_gap");
        let top_pad = crate::theme::layout_f32("drawer_content_pad_top");
        let empty_h = crate::theme::layout_f32("weather_empty_h");
        let hero_h = hero_height(ui);
        let metric_h = metrics_height(ui);
        let meta_digit = digits::digit_font(crate::theme::font_size("meta"));
        let axis_h = crate::widgets::text_metrics::height(ui.ctx(), &meta_digit, InkKind::Digits);
        let (week_title_h, week_row_h, week_title_gap, week_row_gap) = week_metrics(ui);
        let max_days = accel_core::static_config::Static::get()
            .base_i64("weather_forecast_days")
            .max(1) as usize;
        let min_days = crate::theme::layout_f32("weather_week_min_days")
            .round()
            .max(1.0) as usize;
        let layout_metrics = WeatherLayoutMetrics {
            hero_h,
            metrics_h: metric_h,
            chart_min_h: crate::theme::layout_f32("weather_plot_min_h") + axis_h,
            week_title_h,
            week_row_h,
            week_title_gap,
            week_row_gap,
            week_gap: block_gap,
            top_pad,
            gap_max: block_gap,
            gap_min: crate::theme::layout_f32("weather_degrade_gap_min"),
            gap_step: crate::theme::layout_f32("weather_degrade_gap_step"),
            min_days,
            max_days,
            bottom_gap: crate::theme::layout_f32("weather_bottom_gap"),
        };
        let plan = data
            .as_ref()
            .map(|_| plan_weather_layout(ui.available_height(), &layout_metrics));
        let top_extra = plan.map_or((block_gap - top_pad).max(0.0), |p| {
            (p.gap - top_pad).max(0.0)
        });
        let stack_gap = plan.map_or(block_gap, |p| p.gap);

        // PL032：取消整页滚动，天气页不显示错误行；当前城市失败仍弹 toast；正文统一裁剪。
        // 内容区顶已有 drawer_content_pad_top；补足 plan.gap 后，
        // 第一个块距页头正好 gap
        ui.add_space(top_extra);
        let mut stack = crate::widgets::box_stack::BoxStack::with_gap(ui, stack_gap);

        let Some(w) = data else {
            let rect = stack.next(ui, empty_h);
            if loading {
                crate::widgets::empty::card_at(
                    ui,
                    rect,
                    t(Keys::WeatherLoadingTitle),
                    t(Keys::WeatherLoadingBody),
                );
            } else {
                crate::widgets::empty::card_at(
                    ui,
                    rect,
                    t(Keys::WeatherEmptyTitle),
                    t(Keys::WeatherEmptyBody),
                );
            }
            return;
        };

        let plan = plan.expect("data 存在时布局计划必已生成");
        // 第一块：城市 / 温度 / 图标（三列均分）；PL038 英文界面主副名互换
        let (city_primary, city_secondary) = match accel_core::i18n::language() {
            Language::ZhCn => (city.clone(), city_en.clone()),
            Language::EnUs => {
                if city_en.trim().is_empty() {
                    (city.clone(), String::new())
                } else {
                    (city_en.clone(), city.clone())
                }
            }
        };
        let hero = stack.next_with_gap(ui, hero_h, plan.gap);
        draw_weather_hero(ui, hero, &city_primary, &city_secondary, &w, &ink);

        // 第二块：体感 / 湿度 / 风力（三列均分）
        let metrics = stack.next_with_gap(ui, metric_h, plan.gap);
        draw_metrics(ui, metrics, &w, &ink);

        // 第三块：24 小时折线（高度由求解器给出，最低 weather_plot_min_h）
        let chart = stack.next_with_gap(ui, plan.chart_h, layout_metrics.week_gap);
        draw_hourly(ui, chart, &w.hourly, &ink);

        // 第四块：周范围条（天数与是否显示由求解器决定）
        if plan.show_week {
            let week_h = layout_metrics.week_h(plan.days);
            let rect = stack.next(ui, week_h);
            draw_week(ui, rect, &w.daily, plan.days, &ink);
        }
    }
}

/// hero 城市英文名：内置 291 城从 SQLite 快照读 name_en，自定义城市读会话快照
fn city_english_name(state: &crate::bus::UiState, city: &str) -> String {
    if let Some(entry) = accel_core::world_search::by_name(city) {
        return entry.name_en.clone();
    }
    state
        .world_custom_cities
        .get(city)
        .map(|entry| entry.name_en.clone())
        .unwrap_or_default()
}

/// 第一块高度：上下 hero padding + 第一列第一行文字盒高 + 5 +
/// 第二列第二行文字盒高——图标与数字盒不参与定高
fn hero_height(ui: &egui::Ui) -> f32 {
    let title_font = crate::theme::font_medium(crate::theme::font_size("title"));
    let body_font = crate::theme::font_regular(crate::theme::font_size("body"));
    let row1 = crate::widgets::text_metrics::height(ui.ctx(), &title_font, InkKind::Cjk);
    let row2 = crate::widgets::text_metrics::height(ui.ctx(), &body_font, InkKind::Cjk);
    2.0 * crate::theme::layout_f32("weather_block_pad_y")
        + row1
        + crate::theme::layout_f32("weather_row_gap")
        + row2
}

/// 第二块高度：标签行 + 行间距 + 数值行
fn metrics_height(ui: &egui::Ui) -> f32 {
    let label_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let value_font = digits::digit_font(crate::theme::font_size("body"));
    let label_h = crate::widgets::text_metrics::height(ui.ctx(), &label_font, InkKind::Cjk);
    // FIX014.9：Barlow 数值与 digits::draw_bottom 同用 Digits 盒
    let value_h = crate::widgets::text_metrics::height_for(ui.ctx(), &value_font, "0°C");
    label_h + crate::theme::layout_f32("weather_row_gap") + value_h
}

/// 天气页高度求解所需实测块高与 token（每次布局现测，不写死）
struct WeatherLayoutMetrics {
    hero_h: f32,
    metrics_h: f32,
    chart_min_h: f32,
    week_title_h: f32,
    week_row_h: f32,
    week_title_gap: f32,
    week_row_gap: f32,
    week_gap: f32,
    top_pad: f32,
    gap_max: f32,
    gap_min: f32,
    gap_step: f32,
    min_days: usize,
    max_days: usize,
    /// 页面内容底部留白（周块/折线不贴抽屉底）
    bottom_gap: f32,
}

impl WeatherLayoutMetrics {
    /// N 天周块高度：标题 + 标题下间隔 + N 行 + (N−1) 个行间距
    fn week_h(&self, days: usize) -> f32 {
        if days == 0 {
            return 0.0;
        }
        self.week_title_h
            + self.week_title_gap
            + days as f32 * self.week_row_h
            + days.saturating_sub(1) as f32 * self.week_row_gap
    }

    /// 块列表成本：顶层补足间隔 + Σ(块高 + gap_after) + 底部留白
    /// FIX018.14：Frame 已扣 top_pad，实际只补 gap-top_pad，不能再算满 gap
    fn cost(&self, days: usize, gap: f32, show_week: bool) -> f32 {
        let top_extra = (gap - self.top_pad).max(0.0);
        let mut total = top_extra + self.hero_h + gap + self.metrics_h + gap + self.chart_min_h;
        if show_week {
            total += self.week_gap + self.week_h(days);
        }
        total + self.bottom_gap
    }
}

/// 天气页布局结果：天数、gap、周块开关、折线高
#[derive(Clone, Copy, Debug, PartialEq)]
struct WeatherLayoutPlan {
    days: usize,
    gap: f32,
    show_week: bool,
    chart_h: f32,
}

/// 高度求解：先减天数，再压三处 gap，最后关闭周块；全部按实测块高现算
fn plan_weather_layout(viewport_h: f32, m: &WeatherLayoutMetrics) -> WeatherLayoutPlan {
    let finish = |days: usize, gap: f32, show_week: bool, cost: f32| WeatherLayoutPlan {
        days,
        gap,
        show_week,
        chart_h: (viewport_h - (cost - m.chart_min_h)).max(m.chart_min_h),
    };
    // FIX014.11：token 损坏为 0/负值时直接落最低档，禁止 release 死循环
    if m.gap_step <= 0.0 {
        return finish(0, m.gap_min, false, m.cost(m.min_days, m.gap_min, false));
    }
    for days in (m.min_days..=m.max_days).rev() {
        let cost = m.cost(days, m.gap_max, true);
        if cost <= viewport_h {
            return finish(days, m.gap_max, true, cost);
        }
    }
    let mut gap = m.gap_max - m.gap_step;
    while gap >= m.gap_min {
        let cost = m.cost(m.min_days, gap, true);
        if cost <= viewport_h {
            return finish(m.min_days, gap, true, cost);
        }
        gap -= m.gap_step;
    }
    let cost = m.cost(m.min_days, m.gap_min, false);
    if cost <= viewport_h {
        return finish(0, m.gap_min, false, cost);
    }
    WeatherLayoutPlan {
        days: 0,
        gap: m.gap_min,
        show_week: false,
        chart_h: m.chart_min_h,
    }
}

/// 周块标题（布局只允许 3..7 天；语言可注入）
fn week_title_in(language: Language, days: usize) -> &'static str {
    match days {
        7 => accel_core::i18n::tr(language, Keys::WeatherWeek7),
        6 => accel_core::i18n::tr(language, Keys::WeatherWeek6),
        5 => accel_core::i18n::tr(language, Keys::WeatherWeek5),
        4 => accel_core::i18n::tr(language, Keys::WeatherWeek4),
        3 => accel_core::i18n::tr(language, Keys::WeatherWeek3),
        _ => accel_core::i18n::tr(language, Keys::WeatherWeek),
    }
}

/// 周块标题（当前语言）
fn week_title(days: usize) -> &'static str {
    week_title_in(accel_core::i18n::language(), days)
}

/// 周块实测尺寸：标题盒、文字行高、标题下间隔、行间距；图标盒不参与行高
fn week_metrics(ui: &egui::Ui) -> (f32, f32, f32, f32) {
    let title_font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let value_font = digits::digit_font(crate::theme::font_size("body"));
    let title_h = crate::widgets::text_metrics::height(ui.ctx(), &title_font, InkKind::Cjk);
    let text_h = crate::widgets::text_metrics::height(ui.ctx(), &value_font, InkKind::Digits);
    let row_h = text_h;
    let title_gap = crate::theme::layout_f32("weather_week_title_gap");
    let row_gap = crate::theme::spacing_f32("sm");
    (title_h, row_h, title_gap, row_gap)
}

/// 三列均分：返回左/中/右三个等宽矩形（列内无内边距）
fn equal_columns(rect: egui::Rect) -> [egui::Rect; 3] {
    let w = rect.width() / 3.0;
    [
        egui::Rect::from_min_size(rect.min, egui::vec2(w, rect.height())),
        egui::Rect::from_min_size(
            egui::pos2(rect.left() + w, rect.top()),
            egui::vec2(w, rect.height()),
        ),
        egui::Rect::from_min_size(
            egui::pos2(rect.left() + 2.0 * w, rect.top()),
            egui::vec2(w, rect.height()),
        ),
    ]
}

/// 天气城市名适配（PL038.14）：中文沿用 title + 宽度截断；英文按 28→20→16 字号跌落，
/// 超过 10 个字符取前 10 + 省略号；全部档位仍放不下时才按宽度再截断，hover 显示全名。
fn fit_city_name(ui: &egui::Ui, name: &str, max_w: f32) -> (String, egui::FontId, bool) {
    if accel_core::i18n::language() == Language::ZhCn {
        let font = crate::theme::font_medium(crate::theme::font_size("title"));
        let (text, truncated) = crate::widgets::text_fit::fit(ui, name, &font, max_w);
        return (text, font, truncated);
    }
    let over_cap = name.chars().count() > 10;
    let target: String = if over_cap {
        format!("{}…", name.chars().take(10).collect::<String>())
    } else {
        name.to_string()
    };
    for key in ["title", "section", "body"] {
        let font = crate::theme::font_medium(crate::theme::font_size(key));
        let (text, truncated) = crate::widgets::text_fit::fit(ui, &target, &font, max_w);
        if !truncated {
            return (text, font, over_cap);
        }
    }
    let font = crate::theme::font_medium(crate::theme::font_size("body"));
    let (text, _) = crate::widgets::text_fit::fit(ui, &target, &font, max_w);
    (text, font, true)
}

/// 第一块：左列城市/英文名居中，中列温度/描述居中，右列图标盒垂直居中整块
fn draw_weather_hero(
    ui: &egui::Ui,
    rect: egui::Rect,
    city: &str,
    city_en: &str,
    w: &accel_core::types::WeatherData,
    ink: &crate::theme::Ink,
) {
    let cols = equal_columns(rect);
    let gap = crate::theme::layout_f32("weather_row_gap");
    let title_font = crate::theme::font_medium(crate::theme::font_size("title"));
    let title_digit = digits::digit_font(crate::theme::font_size("title"));
    let body_font = crate::theme::font_regular(crate::theme::font_size("body"));
    let body_digit = digits::digit_font(crate::theme::font_size("body"));
    let icon_size = crate::theme::layout_f32("weather_icon_size");
    let pad_y = crate::theme::layout_f32("weather_block_pad_y");
    // 第一行高取第一列城市 CJK 盒；第二行高取第二列描述 CJK 盒（不取 max）
    let row1 = crate::widgets::text_metrics::height(ui.ctx(), &title_font, InkKind::Cjk);
    let row2 = crate::widgets::text_metrics::height(ui.ctx(), &body_font, InkKind::Cjk);
    let row1_bottom = rect.top() + pad_y + row1;
    let row2_bottom = row1_bottom + gap + row2;
    let painter = ui.painter().clone();

    let city_full = city;
    let (city_text, city_font, city_truncated) = fit_city_name(ui, city, cols[0].width());
    let city_ink = text_ink::measure(ui, &city_text, &city_font, InkKind::Cjk);
    painter.text(
        egui::pos2(cols[0].center().x, city_ink.top_for_bottom(row1_bottom)),
        egui::Align2::CENTER_TOP,
        &city_text,
        city_font,
        ink.strong,
    );
    if city_truncated {
        let city_rect = egui::Rect::from_min_size(
            egui::pos2(cols[0].left(), row1_bottom - row1),
            egui::vec2(cols[0].width(), row1),
        );
        let _ = ui
            .interact(
                city_rect,
                egui::Id::unique("weather_city_tip"),
                egui::Sense::hover(),
            )
            .on_hover_text(city_full);
    }

    let temp = format!("{:.1}°", w.temperature);
    digits::draw_bottom(
        &painter,
        row1_bottom,
        cols[1].center().x,
        &temp,
        &title_digit,
        ink.strong,
    );

    if !city_en.is_empty() {
        let en_full = city_en;
        let (en, en_truncated) =
            crate::widgets::text_fit::fit(ui, city_en, &body_digit, cols[0].width());
        // FIX015.24：Barlow 英文名按数字族盒型（FIX014.9 单源映射）
        let en_ink = text_ink::measure(ui, &en, &body_digit, InkKind::Digits);
        painter.text(
            egui::pos2(cols[0].center().x, en_ink.top_for_bottom(row2_bottom)),
            egui::Align2::CENTER_TOP,
            en,
            body_digit,
            ink.meta,
        );
        if en_truncated {
            let en_rect = egui::Rect::from_min_size(
                egui::pos2(cols[0].left(), row2_bottom - row2),
                egui::vec2(cols[0].width(), row2),
            );
            let _ = ui
                .interact(
                    en_rect,
                    egui::Id::unique("weather_city_en_tip"),
                    egui::Sense::hover(),
                )
                .on_hover_text(en_full);
        }
    }

    let desc_full = match accel_core::i18n::language() {
        Language::ZhCn => weather_codes::lookup(w.weather_code).description,
        Language::EnUs => weather_codes::lookup_en(w.weather_code).description,
    };
    let (desc, desc_truncated) =
        crate::widgets::text_fit::fit(ui, desc_full, &body_font, cols[1].width());
    let desc_ink = text_ink::measure(ui, &desc, &body_font, InkKind::Cjk);
    painter.text(
        egui::pos2(cols[1].center().x, desc_ink.top_for_bottom(row2_bottom)),
        egui::Align2::CENTER_TOP,
        desc,
        body_font,
        ink.muted,
    );
    if desc_truncated {
        let desc_rect = egui::Rect::from_min_size(
            egui::pos2(cols[1].left(), row2_bottom - row2),
            egui::vec2(cols[1].width(), row2),
        );
        let _ = ui
            .interact(
                desc_rect,
                egui::Id::unique("weather_desc_tip"),
                egui::Sense::hover(),
            )
            .on_hover_text(desc_full);
    }

    let icon_center = egui::pos2(cols[2].center().x, rect.center().y);
    icons::draw_ink_centered(
        ui,
        icon_center,
        icon_size,
        icon_for_code(w.weather_code),
        ink.muted,
    );
}

/// 第二块：体感/湿度/风力三列；标签中文 meta，数值 Barlow body；左/中/右对齐
fn draw_metrics(
    ui: &egui::Ui,
    rect: egui::Rect,
    w: &accel_core::types::WeatherData,
    ink: &crate::theme::Ink,
) {
    let cols = equal_columns(rect);
    let gap = crate::theme::layout_f32("weather_row_gap");
    let label_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let value_font = digits::digit_font(crate::theme::font_size("body"));
    let label_h = crate::widgets::text_metrics::height(ui.ctx(), &label_font, InkKind::Cjk);
    let value_h = crate::widgets::text_metrics::height_for(ui.ctx(), &value_font, "0°C");
    let label_bottom = rect.top() + label_h;
    let value_bottom = label_bottom + gap + value_h;
    let painter = ui.painter();
    let metrics = [
        (
            t(Keys::WeatherFeels),
            format!("{:.1}°C", w.apparent_temperature),
        ),
        (t(Keys::WeatherHumidity), format!("{:.0}%", w.humidity)),
        (t(Keys::WeatherWind), format!("{:.1}km/h", w.wind_speed)),
    ];
    for (i, (label, value)) in metrics.iter().enumerate() {
        let col = cols[i];
        let label_ink = text_ink::measure(ui, label, &label_font, InkKind::Cjk);
        painter.text(
            egui::pos2(col.center().x, label_ink.top_for_bottom(label_bottom)),
            egui::Align2::CENTER_TOP,
            label,
            label_font.clone(),
            ink.muted,
        );
        digits::draw_bottom(
            painter,
            value_bottom,
            col.center().x,
            value,
            &value_font,
            ink.body,
        );
    }
}

/// 3 小时间隔标注点：3/6/9/12/15/18/21（首尾不标，24 点数据）
fn temp_label_indices(len: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = 3;
    while i < len.saturating_sub(1) {
        out.push(i);
        i += 3;
    }
    out
}

/// 第三块：24 小时折线，每小时一个圆点；温度标签每 3 小时画在圆点上方 5px
fn draw_hourly(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    hourly: &[HourlyPoint],
    ink: &crate::theme::Ink,
) {
    let hours: Vec<&HourlyPoint> = hourly.iter().take(24).collect();
    if hours.len() < 2 {
        return;
    }
    let accent = crate::theme::accent_color();
    let point_radius = crate::theme::layout_f64("weather_point_radius");
    let label_gap = crate::theme::layout_f32("weather_point_label_gap");
    let line_width = crate::theme::layout_f64("weather_line_width");
    let meta_digit = digits::digit_font(crate::theme::font_size("meta"));
    let meta_h = crate::widgets::text_metrics::height(ui.ctx(), &meta_digit, InkKind::Digits);
    let axis_h = meta_h;
    let plot_h = (rect.height() - axis_h).max(1.0);

    let temps: Vec<f64> = hours.iter().map(|h| h.temperature).collect();
    let lo = temps.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = temps.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = (hi - lo).max(1.0);
    let y_lo = lo - span * 0.30;
    let y_hi = hi + span * 0.40;
    let n = hours.len();

    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        let plot_response = egui_plot::Plot::new("hourly_temp")
            .height(plot_h)
            .show_axes(false)
            .show_grid(false)
            .show_background(false)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .allow_double_click_reset(false)
            .set_margin_fraction(egui::vec2(0.04, 0.10))
            .default_x_bounds(-0.6, (n - 1) as f64 + 0.6)
            .default_y_bounds(y_lo, y_hi)
            .show(ui, |plot_ui| {
                for k in 1..=4 {
                    let y = y_lo + (y_hi - y_lo) * (k as f64 / 5.0);
                    plot_ui.hline(egui_plot::HLine::new(format!("grid{k}"), y).stroke(
                        egui::Stroke::new(0.8, crate::theme::with_alpha(ink.muted, 40)),
                    ));
                }
                let pts: Vec<[f64; 2]> = hours
                    .iter()
                    .enumerate()
                    .map(|(i, h)| [i as f64, h.temperature])
                    .collect();
                plot_ui.line(
                    egui_plot::Line::new(t(Keys::WeatherTemp), pts.clone())
                        .color(accent)
                        .width(line_width),
                );
                plot_ui.points(
                    egui_plot::Points::new(t(Keys::WeatherHourly), pts)
                        .color(accent)
                        .radius(point_radius),
                );
            });
        let transform = plot_response.transform;
        let plot_rect = plot_response.response.rect;
        // 图外时间轴：按数据点坐标对齐，首尾夹在轴内（先分配，避免同时持有 ui 借用）
        let (axis, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), axis_h),
            egui::Sense::hover(),
        );
        let painter = ui.painter();
        for &i in &temp_label_indices(n) {
            let h = hours[i];
            let text = format!("{:.0}°", h.temperature);
            let w = digits::text_width(painter, &text, &meta_digit);
            let p =
                transform.position_from_point(&egui_plot::PlotPoint::new(i as f64, h.temperature));
            let x =
                p.x.clamp(plot_rect.left() + w / 2.0, plot_rect.right() - w / 2.0);
            let mut bottom = p.y - point_radius - label_gap;
            if bottom - meta_h < plot_rect.top() {
                bottom = p.y + point_radius + label_gap + meta_h;
            }
            digits::draw_bottom(painter, bottom, x, &text, &meta_digit, ink.strong);
        }

        for &i in &[0, n / 3, (2 * n) / 3, n - 1] {
            let time = hours[i].time.get(11..16).unwrap_or("--:--");
            let w = digits::text_width(painter, time, &meta_digit);
            let p = transform.position_from_point(&egui_plot::PlotPoint::new(i as f64, y_lo));
            let cx = p.x.clamp(axis.left() + w / 2.0, axis.right() - w / 2.0);
            digits::draw_bottom(painter, axis.bottom(), cx, time, &meta_digit, ink.meta);
        }
    });
}

/// 单个温度段的固定槽参数：负号槽是否生效 + 数字槽数（1/2）
#[derive(Clone, Copy)]
struct TempSlots {
    sign_w: f32,
    cell: f32,
    dot_w: f32,
    has_sign: bool,
    digit_slots: f32,
}

/// 按固定槽位画低温/高温段：负号槽按周数据决定是否占宽；数字右对齐；
/// ° 固定在数字槽之后
fn draw_temp_segment(
    painter: &egui::Painter,
    font: &egui::FontId,
    part: &str,
    seg_x: f32,
    bottom: f32,
    color: egui::Color32,
    slots: TempSlots,
) {
    let (neg, rest) = match part.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, part),
    };
    let digits_part = rest.strip_suffix('°').unwrap_or(rest);
    debug_assert!(
        digits_part.chars().count() <= slots.digit_slots as usize,
        "七日温度位数超出槽位: {part}"
    );
    let sign_w = if slots.has_sign { slots.sign_w } else { 0.0 };
    if slots.has_sign && neg {
        digits::draw_bottom(painter, bottom, seg_x + sign_w / 2.0, "-", font, color);
    }
    let digit_right = seg_x + sign_w + slots.digit_slots * slots.cell;
    let digit_w = digits::text_width(painter, digits_part, font);
    digits::draw_bottom(
        painter,
        bottom,
        digit_right - digit_w / 2.0,
        digits_part,
        font,
        color,
    );
    digits::draw_bottom(
        painter,
        bottom,
        seg_x + sign_w + slots.digit_slots * slots.cell + slots.dot_w / 2.0,
        "°",
        font,
        color,
    );
}

/// 第四块：七日标题 + 周范围 + N 行（日期 / 图标 / 范围条 / 低高值），
/// 日期与温度固定槽宽，行高只取文字盒，图标盒独立居中，剩余宽度按 1:8:1 分给左右空隙与横线
fn draw_week(
    ui: &egui::Ui,
    rect: egui::Rect,
    daily: &[accel_core::types::DailyPoint],
    show_days: usize,
    ink: &crate::theme::Ink,
) {
    let days: Vec<&accel_core::types::DailyPoint> = daily.iter().take(show_days).collect();
    if days.is_empty() {
        return;
    }
    let week_min = days.iter().map(|d| d.t_min).fold(f64::INFINITY, f64::min);
    let week_max = days
        .iter()
        .map(|d| d.t_max)
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (week_max - week_min).max(0.001);
    let title_font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let range_font = digits::digit_font(crate::theme::font_size("meta"));
    let body_digit = digits::digit_font(crate::theme::font_size("body"));
    let title_h = crate::widgets::text_metrics::height(ui.ctx(), &title_font, InkKind::Cjk);
    let text_h = crate::widgets::text_metrics::height(ui.ctx(), &body_digit, InkKind::Digits);
    let icon_size = crate::theme::layout_f32("weather_week_icon_size");
    let icon_gap = crate::theme::layout_f32("weather_week_date_icon_gap");
    let title_gap = crate::theme::layout_f32("weather_week_title_gap");
    let row_h = text_h;
    let row_gap = crate::theme::spacing_f32("sm");
    let bar_h = crate::theme::layout_f32("weather_week_bar_h");
    let bar_radius = crate::theme::layout_f32("weather_week_bar_radius");
    let min_fill = crate::theme::layout_f32("weather_week_bar_min_fill");
    let painter = ui.painter();
    let title_bottom = rect.top() + title_h;

    let title = week_title(days.len());
    let title_ink = text_ink::measure(ui, title, &title_font, InkKind::Cjk);
    painter.text(
        egui::pos2(rect.left(), title_ink.top_for_bottom(title_bottom)),
        egui::Align2::LEFT_TOP,
        title,
        title_font,
        ink.muted,
    );
    let range_text = format!("{week_min:.0}° — {week_max:.0}°");
    let range_ink = text_ink::measure(ui, &range_text, &range_font, InkKind::Digits);
    painter.text(
        egui::pos2(rect.right(), range_ink.top_for_bottom(title_bottom)),
        egui::Align2::RIGHT_TOP,
        range_text,
        range_font,
        ink.meta,
    );

    let date_texts: Vec<String> = days
        .iter()
        .map(|d| d.date.get(5..10).unwrap_or(&d.date).to_string())
        .collect();
    let low_texts: Vec<String> = days.iter().map(|d| format!("{:.0}°", d.t_min)).collect();
    let high_texts: Vec<String> = days.iter().map(|d| format!("{:.0}°", d.t_max)).collect();
    let value_texts: Vec<String> = low_texts
        .iter()
        .zip(high_texts.iter())
        .map(|(low, high)| format!("{low}/{high}"))
        .collect();
    // 日期固定槽：4 数字槽 + 连字符槽（与 7 天具体日期无关）
    let date_w = digits::text_width(painter, "00-00", &body_digit);
    let cell = digits::cell_width(painter, &body_digit);
    let sign_w = digits::text_width(painter, "-", &body_digit);
    let dot_w = digits::text_width(painter, "°", &body_digit);
    let slash_w = digits::text_width(painter, "/", &body_digit);
    let digit_count = |t: &str| {
        t.trim_end_matches('°')
            .trim_start_matches('-')
            .chars()
            .count()
    };
    // 负号槽/十位槽由本周是否出现决定；出现一次则整周生效
    let low_sign = low_texts.iter().any(|t| t.starts_with('-'));
    let high_sign = high_texts.iter().any(|t| t.starts_with('-'));
    let low_digits = if low_texts.iter().any(|t| digit_count(t) >= 2) {
        2.0
    } else {
        1.0
    };
    let high_digits = if high_texts.iter().any(|t| digit_count(t) >= 2) {
        2.0
    } else {
        1.0
    };
    let low_slots = TempSlots {
        sign_w,
        cell,
        dot_w,
        has_sign: low_sign,
        digit_slots: low_digits,
    };
    let high_slots = TempSlots {
        sign_w,
        cell,
        dot_w,
        has_sign: high_sign,
        digit_slots: high_digits,
    };
    let low_w = if low_sign { sign_w } else { 0.0 } + low_digits * cell + dot_w;
    let high_w = if high_sign { sign_w } else { 0.0 } + high_digits * cell + dot_w;
    let temp_w = low_w + slash_w + high_w;
    let temp_start = rect.right() - temp_w;
    let gap_ratio = crate::theme::layout_f32("weather_week_bar_gap_ratio");
    let bar_ratio = crate::theme::layout_f32("weather_week_bar_ratio");
    let icon_box = icon_size;
    let remaining = (rect.width() - date_w - icon_gap - icon_box - temp_w).max(0.0);
    let unit = remaining / (2.0 * gap_ratio + bar_ratio).max(0.001);
    let gap = unit * gap_ratio;
    let bar_w = (unit * bar_ratio).max(1.0);
    let row_radius = egui::epaint::CornerRadius::same(bar_radius.round() as u8);

    for (i, d) in days.iter().enumerate() {
        let top = rect.top() + title_h + title_gap + i as f32 * (row_h + row_gap);
        let row = egui::Rect::from_min_size(
            egui::pos2(rect.left(), top),
            egui::vec2(rect.width(), row_h),
        );
        let text_bottom = row.center().y + text_h / 2.0;

        // 日期：固定槽宽、槽内居中、盒中线 = 行中线
        digits::draw_bottom(
            painter,
            text_bottom,
            rect.left() + date_w / 2.0,
            &date_texts[i],
            &body_digit,
            ink.muted,
        );
        // 图标盒：边长取图标 token，盒中线 = 行中线
        icons::draw(
            painter,
            egui::pos2(
                rect.left() + date_w + icon_gap + icon_box / 2.0,
                row.center().y,
            ),
            icon_box,
            icon_for_code(d.weather_code),
            ink.muted,
        );
        // 温度：固定槽宽、整体右对齐；低温段 / 斜杠 / 高温段位置固定
        let (low, high) = value_texts[i]
            .split_once('/')
            .unwrap_or((&value_texts[i], ""));
        draw_temp_segment(
            painter,
            &body_digit,
            low,
            temp_start,
            text_bottom,
            ink.strong,
            low_slots,
        );
        draw_temp_segment(
            painter,
            &body_digit,
            high,
            temp_start + low_w + slash_w,
            text_bottom,
            ink.strong,
            high_slots,
        );
        digits::draw_bottom(
            painter,
            text_bottom,
            temp_start + low_w + slash_w / 2.0,
            "/",
            &body_digit,
            ink.strong,
        );

        let bar_x = rect.left() + date_w + icon_gap + icon_box + gap;
        let track = egui::Rect::from_min_size(
            egui::pos2(bar_x, row.center().y - bar_h / 2.0),
            egui::vec2(bar_w, bar_h),
        );
        painter.rect_filled(track, row_radius, crate::theme::track_color());
        let lo = ((d.t_min - week_min) / span) as f32;
        let hi = ((d.t_max - week_min) / span) as f32;
        let fill_left = track.left() + bar_w * lo;
        let remaining_fill = (track.right() - fill_left).max(1.0);
        let fill_w = (bar_w * (hi - lo)).max(min_fill).min(remaining_fill);
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(fill_left, track.top()),
                egui::vec2(fill_w, bar_h),
            ),
            row_radius,
            crate::theme::accent_color(),
        );
    }
}

// ===== src/pages/weather.rs 说明区 =====
// 输入：UiState.world_hero_city + weather/loading + world_custom_cities
// 输出：第一块三列（城市/温度/图标）+ 三列指标 + 24h 折线 + 周范围条
// 逻辑步骤：hero 城市（last_city 只作回退）→ 数据/空态 →
//   求解器按可用高现算 days/gap/周块开关/chart_h → 第一块 hero → 第二块指标 →
//   第三块折线 → 第四块周范围条（3..7 行）；顶部与块间距由求解器给出
// 设计理由（PL029/PL031/PL032）：天气城市跟随世界页 hero，删除城市下拉/刷新/17 城表/
//   SetWeatherCity；第一行 title 28（温度 Barlow）、第二行 body 16（英文 Barlow/
//   描述 MiSans）；图标 36 盒垂直居中整块；三列等宽、内容水平居中；折线每小时圆点，
//   温度每 3 小时标在圆点上方 5px；周块标题/范围同 meta 档，标题下 token 间隔；
//   日期固定 4 数字 + 连字符槽、槽内居中；日期后 token 图标盒（边长 token=12）；剩余
//   宽度按 1:8:1 分给左右空隙与横线；温度固定“负号+2 数字+°+/+负号+2 数字+°”槽、右对齐；
//   PL031 高度不足先减周块天数，再压三处 gap，最后关闭周块；hero 与指标不压缩；
//   PL032 取消整页 ScrollArea 与 UI 错误行；正文由 Pages 统一裁剪
// 异常处理：无数据分加载/空态；失败保留旧值、天气页不显示错误行；当前城市失败仍弹 toast；<2 个逐小时点跳过
// 关联配置：ui.json page_box_gap/drawer_content_pad_top/weather_* /
//   weather_week_min_days/weather_degrade_gap_min/weather_degrade_gap_step；
//   消费方：pages::Pages 抽屉
#[cfg(test)]
mod tests {
    use super::{
        WeatherLayoutMetrics, equal_columns, icon_for_code, plan_weather_layout,
        temp_label_indices, week_title_in,
    };
    use accel_core::types::Language;

    /// 合成块高（测试夹具；实现不依赖这些数值）
    fn layout_metrics() -> WeatherLayoutMetrics {
        WeatherLayoutMetrics {
            hero_h: 10.0,
            metrics_h: 5.0,
            chart_min_h: 20.0,
            week_title_h: 3.0,
            week_row_h: 4.0,
            week_title_gap: 2.0,
            week_row_gap: 1.0,
            week_gap: 7.0,
            top_pad: 1.0,
            gap_max: 20.0,
            gap_min: 10.0,
            gap_step: 1.0,
            min_days: 3,
            max_days: 7,
            bottom_gap: 2.0,
        }
    }

    #[test]
    fn week_title_tracks_days() {
        let zh = Language::ZhCn;
        assert_eq!(week_title_in(zh, 7), "七日天气预测");
        assert_eq!(week_title_in(zh, 6), "六日天气预测");
        assert_eq!(week_title_in(zh, 5), "五日天气预测");
        assert_eq!(week_title_in(zh, 4), "四日天气预测");
        assert_eq!(week_title_in(zh, 3), "三日天气预测");
        assert_eq!(week_title_in(Language::EnUs, 7), "7-day forecast");
    }

    #[test]
    fn layout_plan_drops_days_before_gap() {
        let m = layout_metrics();
        // 每个天数恰好放下时保持该天数；少 0.1 降一天（3 日转 gap 档）
        for days in (m.min_days..=m.max_days).rev() {
            let cost = m.cost(days, m.gap_max, true);
            let p = plan_weather_layout(cost, &m);
            assert_eq!(p.days, days, "恰好放下应保持 {days} 日");
            assert_eq!(p.gap, m.gap_max);
            assert!(p.show_week);
            assert!((p.chart_h - m.chart_min_h).abs() < 1e-3);
            if days > m.min_days {
                let p = plan_weather_layout(cost - 0.1, &m);
                assert_eq!(p.days, days - 1, "少 0.1 应降到 {} 日", days - 1);
            }
        }
    }

    #[test]
    fn layout_reserves_bottom_gap() {
        // 周块/折线底部留 weather_bottom_gap，不贴抽屉底
        let m = layout_metrics();
        let full = m.cost(m.max_days, m.gap_max, true);
        let no_week = m.cost(0, m.gap_max, false);
        assert!(m.bottom_gap > 0.0);
        assert!(
            (full - (no_week + m.week_gap + m.week_h(m.max_days))).abs() < 1e-4,
            "周块成本应含底部留白且只多周块与 G3"
        );
    }

    #[test]
    fn layout_plan_zero_step_falls_back_without_loop() {
        // FIX014.11：token 损坏为 0 时直接最低档，不进入死循环
        let mut m = layout_metrics();
        m.gap_step = 0.0;
        let p = plan_weather_layout(0.0, &m);
        assert_eq!(p.days, 0);
        assert!(!p.show_week);
        assert_eq!(p.gap, m.gap_min);
    }

    #[test]
    fn layout_plan_shrinks_gap_then_removes_week() {
        let m = layout_metrics();
        let at_3_gap_max = m.cost(m.min_days, m.gap_max, true);
        let p = plan_weather_layout(at_3_gap_max - 0.1, &m);
        assert_eq!(p.days, m.min_days);
        assert!(p.gap < m.gap_max);
        assert!(p.show_week);

        let at_3_gap_min = m.cost(m.min_days, m.gap_min, true);
        let p = plan_weather_layout(at_3_gap_min, &m);
        assert_eq!(p.gap, m.gap_min);
        assert!(p.show_week);

        // 三日 + gap 下限仍差 0.1 → 周块关闭
        let p = plan_weather_layout(at_3_gap_min - 0.1, &m);
        assert_eq!(p.days, 0);
        assert!(!p.show_week);
        assert_eq!(p.gap, m.gap_min);
    }

    #[test]
    fn layout_plan_below_floor_returns_no_week_min_chart() {
        let m = layout_metrics();
        let floor = m.cost(m.min_days, m.gap_min, false);
        let p = plan_weather_layout(floor - 0.1, &m);
        assert_eq!(p.days, 0);
        assert!(!p.show_week);
        assert_eq!(p.gap, m.gap_min);
        assert_eq!(p.chart_h, m.chart_min_h);
    }

    #[test]
    fn icon_mapping_covers_wmo_segments() {
        use crate::widgets::icons::Icon;
        assert_eq!(icon_for_code(0), Icon::Sun);
        assert_eq!(icon_for_code(2), Icon::Sun);
        assert_eq!(icon_for_code(3), Icon::Cloud);
        assert_eq!(icon_for_code(45), Icon::Fog);
        assert_eq!(icon_for_code(63), Icon::Rain);
        assert_eq!(icon_for_code(81), Icon::Rain);
        assert_eq!(icon_for_code(73), Icon::Snow);
        assert_eq!(icon_for_code(86), Icon::Snow);
        assert_eq!(icon_for_code(95), Icon::Storm);
        assert_eq!(icon_for_code(42), Icon::Cloud);
    }

    #[test]
    fn three_columns_split_evenly() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(300.0, 40.0));
        let cols = equal_columns(rect);
        assert!((cols[0].width() - 100.0).abs() < 1e-5);
        assert!((cols[1].left() - 110.0).abs() < 1e-5);
        assert!((cols[2].left() - 210.0).abs() < 1e-5);
        assert!((cols[2].right() - 310.0).abs() < 1e-5);
    }

    #[test]
    fn temp_labels_skip_first_and_last() {
        assert_eq!(temp_label_indices(24), vec![3, 6, 9, 12, 15, 18, 21]);
        assert_eq!(temp_label_indices(4), Vec::<usize>::new());
        assert_eq!(temp_label_indices(2), Vec::<usize>::new());
    }
}
