//! 闹钟页（PL033）：固定头（一次性快速闹钟 hero + 快捷添加）+ 独立滚动列表 +
//! 固定 Footer；快捷添加只启动内存倒计时，不生成闹钟卡。纯函数可测。
//! Hero 激活行 = “还剩” + digits 等宽数字串，行盒高按原三行几何固定。

use crate::i18n::{Keys, fill, t};
use crate::widgets::{digits, field, icons, switch};
use accel_core::alarm::{default_sound_type, default_sound_value};
use accel_core::types::{FrontendCommand, Language};
use chrono::Local;

/// 快捷按钮文案（纯函数可测；语言可注入）：分钟数 → 15分钟 / 30分钟 / 1小时 / 2小时
pub fn quick_label_in(language: Language, minutes: i64) -> String {
    match minutes {
        60 => fill(
            accel_core::i18n::tr(language, Keys::AlarmQuickHour),
            &[("hours", "1")],
        ),
        120 => fill(
            accel_core::i18n::tr(language, Keys::AlarmQuickHour),
            &[("hours", "2")],
        ),
        _ => fill(
            accel_core::i18n::tr(language, Keys::AlarmQuickMinutes),
            &[("minutes", &minutes.to_string())],
        ),
    }
}

/// 快捷按钮文案（当前语言）
pub fn quick_label(minutes: i64) -> String {
    quick_label_in(accel_core::i18n::language(), minutes)
}

/// 剩余秒数（纯函数可测）：向上取整，点击瞬间即显示完整时长；已过期 = 0
pub fn remaining_secs(target: chrono::DateTime<Local>, now: chrono::DateTime<Local>) -> i64 {
    let ms = (target - now).num_milliseconds();
    if ms <= 0 { 0 } else { (ms + 999) / 1000 }
}

/// 倒计时文案（纯函数可测）：HH:MM:SS；小时位超过两位自然扩展，不截断
pub fn format_countdown(total_secs: i64) -> String {
    let secs = total_secs.max(0);
    format!(
        "{:02}:{:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

/// Hero 内容区左右分栏（纯函数可测）：扣掉左右 pad_x 后按 left:right 分宽；
/// 列矩形取 Hero 全高，供右列图标居中
pub fn hero_columns(
    hero: egui::Rect,
    pad_x: f32,
    left: f32,
    right: f32,
) -> (egui::Rect, egui::Rect) {
    let total = (left + right).max(1.0);
    let content_left = hero.left() + pad_x;
    let content_right = hero.right() - pad_x;
    let content_w = (content_right - content_left).max(0.0);
    let left_w = content_w * left / total;
    let split = content_left + left_w;
    let left_col = egui::Rect::from_min_max(
        egui::pos2(content_left, hero.top()),
        egui::pos2(split, hero.bottom()),
    );
    let right_col = egui::Rect::from_min_max(
        egui::pos2(split, hero.top()),
        egui::pos2(content_right, hero.bottom()),
    );
    (left_col, right_col)
}

/// 图标盒在列内水平垂直居中（纯函数可测）
pub fn reset_box(column: egui::Rect, size: f32) -> egui::Rect {
    egui::Rect::from_center_size(column.center(), egui::vec2(size, size))
}

/// 时间输入归一化（PL038.16）：全角数字/冒号转半角；1–2 位补 `:00`，3 位按 H:MM，
/// 4 位按 HH:MM，冒号格式补零；其余原样交给 `valid_hhmm` 拒绝。
pub fn normalize_alarm_time_input(text: &str) -> String {
    let mut half = String::new();
    for ch in text.trim().chars() {
        let mapped = match ch {
            '０'..='９' => char::from_u32('0' as u32 + (ch as u32 - '０' as u32)).unwrap_or(ch),
            '：' => ':',
            '　' => ' ',
            _ => ch,
        };
        half.push(mapped);
    }
    let compact: String = half.chars().filter(|c| *c != ' ').collect();
    if let Some((h, m)) = compact.split_once(':') {
        if !h.is_empty()
            && !m.is_empty()
            && h.len() <= 2
            && m.len() <= 2
            && h.chars().all(|c| c.is_ascii_digit())
            && m.chars().all(|c| c.is_ascii_digit())
            && let (Ok(hv), Ok(mv)) = (h.parse::<u32>(), m.parse::<u32>())
        {
            return format!("{hv:02}:{mv:02}");
        }
        return compact;
    }
    if !compact.is_empty() && compact.chars().all(|c| c.is_ascii_digit()) {
        return match compact.len() {
            1 | 2 => format!("{:02}:00", compact.parse::<u32>().unwrap_or(0)),
            3 => format!("0{}:{}", &compact[..1], &compact[1..]),
            4 => format!("{}:{}", &compact[..2], &compact[2..]),
            _ => compact,
        };
    }
    compact
}

/// HH:MM 合法性（纯函数可测，A008 #13）：两位小时(00-23)+冒号+两位分钟(00-59)
pub fn valid_hhmm(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 5
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[2] == b':'
        && b[3].is_ascii_digit()
        && b[4].is_ascii_digit()
        && text[0..2].parse::<u8>().is_ok_and(|h| h <= 23)
        && text[3..5].parse::<u8>().is_ok_and(|m| m <= 59)
}

impl crate::pages::Page for crate::pages::AlarmPage {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut crate::bus::UiState, bus: &crate::bus::Bus) {
        let ink = crate::theme::ink();
        state.armed_delete_tick();

        let avail = ui.max_rect();
        let footer_h = footer_height(ui);
        let body_h = (avail.height() - footer_h - crate::theme::layout_f32("footer_gap")).max(0.0);
        let body_rect = egui::Rect::from_min_size(avail.min, egui::vec2(avail.width(), body_h));
        let footer_rect = egui::Rect::from_min_size(
            egui::pos2(
                avail.left(),
                body_rect.bottom() + crate::theme::layout_f32("footer_gap"),
            ),
            egui::vec2(avail.width(), footer_h),
        );

        let hero_h = hero_height(ui);
        let quick_h = quick_row_height(ui);
        let gap = crate::widgets::box_stack::gap();
        let header_h = (hero_h + gap + quick_h + gap).min(body_h);
        let header_rect =
            egui::Rect::from_min_size(body_rect.min, egui::vec2(body_rect.width(), header_h));
        let list_rect = egui::Rect::from_min_max(
            egui::pos2(body_rect.left(), header_rect.bottom()),
            body_rect.max,
        );

        let quick_target = state.quick_alarm_target;
        if header_h > crate::theme::layout_f64("list_visible_eps") {
            ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
                ui.set_clip_rect(header_rect);
                let mut stack = crate::widgets::box_stack::BoxStack::new(ui);
                let hero = stack.next(ui, hero_h);
                draw_hero(ui, hero, quick_target, bus, &ink);
                let quick = stack.next(ui, quick_h);
                draw_quick_row(ui, quick, bus, &ink);
            });
        }

        if state.alarms.is_empty() {
            if list_rect.height() >= crate::widgets::empty::min_height(ui) {
                crate::widgets::empty::card_at(
                    ui,
                    list_rect,
                    t(Keys::AlarmEmptyTitle),
                    t(Keys::AlarmEmptyBody),
                );
            }
        } else {
            // PL034：照倒计时跌落——视口不足一行时整块不画，避免卡片穿到 Footer
            let row_h = alarm_row_height(ui);
            if list_rect.height() + crate::theme::layout_f64("list_visible_eps") >= row_h {
                crate::widgets::list_scroll::show(
                    ui,
                    list_rect,
                    "alarm_list",
                    "LAYOUT_ALARM_LIST",
                    &mut self.list_scroll,
                    |ui| {
                        let mut stack = crate::widgets::box_stack::BoxStack::new(ui);
                        let alarms = state.alarms.clone();
                        let pulse = crate::widgets::motion::list_pulse(ui.ctx(), state, "alarm");
                        let last = alarms.len().saturating_sub(1);
                        let label_max_w = (ui.available_width()
                            - crate::theme::layout_f32("alarm_row_pad_left")
                            - crate::theme::layout_f32("alarm_row_pad_right"))
                        .max(0.0);
                        let pulse_base = crate::theme::layout_f64("list_pulse_base");
                        let pulse_span = crate::theme::layout_f64("list_pulse_span");
                        for (i, alarm) in alarms.iter().enumerate() {
                            let m = alarm_row_metrics(ui, alarm, label_max_w);
                            let rect = stack.next(ui, row_h);
                            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                                if i == last && pulse < 1.0 {
                                    ui.set_opacity(pulse_base + pulse_span * pulse);
                                }
                                draw_alarm_row(ui, rect, state, bus, alarm, &m, &ink);
                            });
                        }
                    },
                );
            }
        }

        ui.scope_builder(egui::UiBuilder::new().max_rect(footer_rect), |ui| {
            draw_footer(ui, state, bus);
        });
    }
}

/// hero 盒高：与倒计时页同一套三行几何
fn hero_height(ui: &egui::Ui) -> f32 {
    let label_font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let big_font = crate::theme::font_semibold(crate::theme::font_size("title"));
    let date_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let line1 = crate::widgets::text_metrics::height(
        ui.ctx(),
        &label_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let line2 = crate::widgets::text_metrics::height(
        ui.ctx(),
        &big_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let line3 = crate::widgets::text_metrics::height(
        ui.ctx(),
        &date_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    2.0 * crate::theme::layout_f32("hero_pad_y")
        + line1
        + crate::theme::layout_f32("hero_line_gap")
        + line2
        + crate::theme::layout_f32("hero_line_gap")
        + line3
}

/// hero：无目标时固定空态；有目标时同一行显示“还剩” + 等宽 HH:MM:SS，
/// 响铃行显示本地目标；行盒高始终按三行几何固定，不按数字字体重算。
/// 右侧 48×48 重置图标盒（7:3 右列内居中）：点击发 CancelQuickAlarm，hover 灰→金
fn draw_hero(
    ui: &egui::Ui,
    rect: egui::Rect,
    target: Option<chrono::DateTime<Local>>,
    bus: &crate::bus::Bus,
    ink: &crate::theme::Ink,
) {
    let label_font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let big_font = crate::theme::font_semibold(crate::theme::font_size("title"));
    let date_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let pad_x = crate::theme::layout_f32("hero_pad_x");
    let pad_y = crate::theme::layout_f32("hero_pad_y");
    let line_gap = crate::theme::layout_f32("hero_line_gap");
    let line1 = crate::widgets::text_metrics::height(
        ui.ctx(),
        &label_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let line2 = crate::widgets::text_metrics::height(
        ui.ctx(),
        &big_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let line3 = crate::widgets::text_metrics::height(
        ui.ctx(),
        &date_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(
        rect,
        egui::epaint::CornerRadius::same(crate::theme::radius_px("md") as u8),
        crate::theme::card_bg(),
    );
    painter.rect_stroke(
        rect,
        egui::epaint::CornerRadius::same(crate::theme::radius_px("md") as u8),
        egui::Stroke::new(
            crate::theme::layout_f64("hero_border"),
            crate::theme::accent_color(),
        ),
        egui::StrokeKind::Inside,
    );
    let label = t(Keys::AlarmHeroLabel);
    let label_ink = crate::widgets::text_ink::measure(
        ui,
        label,
        &label_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let top = rect.top() + pad_y;
    let line1_bottom = top + line1;
    painter.text(
        egui::pos2(rect.left() + pad_x, label_ink.top_for_bottom(line1_bottom)),
        egui::Align2::LEFT_TOP,
        label,
        label_font,
        ink.muted,
    );
    let line2_bottom = line1_bottom + line_gap + line2;
    let line2_center = line2_bottom - line2 / 2.0;
    match target {
        Some(target) => {
            // PL033：抄倒计时 hero 的等宽公式——前缀“还剩”走中文族，
            // 数字走 digits 固定槽宽（不随 0/1 变化），行盒高仍按 line2 固定
            let prefix = t(Keys::AlarmRemaining);
            let prefix_font = crate::theme::font_regular(crate::theme::font_size("title"));
            let digit_font = digits::digit_font(crate::theme::font_size("title"));
            let countdown = format_countdown(remaining_secs(target, Local::now()));
            let prefix_w = ui
                .painter()
                .layout_no_wrap(prefix.to_string(), prefix_font.clone(), ink.strong)
                .rect
                .width();
            let countdown_w = digits::text_width(ui.painter(), &countdown, &digit_font);
            let x = rect.left() + pad_x;
            let prefix_y = crate::widgets::text_ink::top_for_center(
                ui,
                prefix,
                &prefix_font,
                crate::widgets::text_ink::InkKind::Cjk,
                line2_center,
            );
            painter.text(
                egui::pos2(x, prefix_y),
                egui::Align2::LEFT_TOP,
                prefix,
                prefix_font,
                crate::theme::accent_color(),
            );
            digits::draw_center(
                &painter,
                line2_center,
                x + prefix_w + crate::theme::layout_f32("hero_box_gap") + countdown_w / 2.0,
                &countdown,
                &digit_font,
                ink.strong,
            );
        }
        None => {
            let empty = t(Keys::AlarmNoQuick);
            let empty_ink = crate::widgets::text_ink::measure(
                ui,
                empty,
                &big_font,
                crate::widgets::text_ink::InkKind::Cjk,
            );
            painter.text(
                egui::pos2(rect.left() + pad_x, empty_ink.top_for_bottom(line2_bottom)),
                egui::Align2::LEFT_TOP,
                empty,
                big_font,
                ink.muted,
            );
        }
    }
    let line3_bottom = line2_bottom + line_gap + line3;
    let date = match target {
        Some(target) => fill(
            t(Keys::AlarmRingAt),
            &[("time", &target.format("%Y-%m-%d %H:%M:%S").to_string())],
        ),
        None => t(Keys::AlarmRingAtNone).to_string(),
    };
    let date_ink = crate::widgets::text_ink::measure(
        ui,
        &date,
        &date_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    painter.text(
        egui::pos2(rect.left() + pad_x, date_ink.top_for_bottom(line3_bottom)),
        egui::Align2::LEFT_TOP,
        &date,
        date_font,
        ink.meta,
    );
    // 右列：内容区 7:3 分栏，48×48 重置图标在右列内水平垂直居中
    let split_left = crate::theme::layout_f32("alarm_quick_hero_split_left");
    let split_right = crate::theme::layout_f32("alarm_quick_hero_split_right");
    let (_, right_col) = hero_columns(rect, pad_x, split_left, split_right);
    let reset_size = crate::theme::layout_f32("hero_reset_size");
    let reset_rect = reset_box(right_col, reset_size);
    let enabled = target.is_some();
    let reset_resp = ui.interact(
        reset_rect,
        egui::Id::unique("quick_alarm_reset"),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let reset_resp = if enabled {
        reset_resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        reset_resp
    };
    let hover = if enabled {
        crate::widgets::motion::hover_t(
            ui.ctx(),
            egui::Id::unique("quick_alarm_reset_hover"),
            reset_resp.hovered(),
            crate::theme::motion_ms("card_hover_ms"),
        )
    } else {
        0.0
    };
    let base_color = if enabled { ink.meta } else { ink.muted };
    if reset_resp.has_focus() {
        ui.painter().rect_stroke(
            reset_rect.expand(1.0),
            egui::epaint::CornerRadius::same(crate::theme::radius_px("md") as u8),
            egui::Stroke::new(
                crate::theme::layout_f64("alarm_quick_focus_stroke"),
                ink.knob,
            ),
            egui::StrokeKind::Inside,
        );
    }
    icons::draw(
        &painter,
        reset_rect.center(),
        reset_size,
        icons::Icon::Refresh,
        crate::widgets::motion::lerp_color(base_color, crate::theme::accent_color(), hover),
    );
    if enabled && crate::widgets::interaction::clicked_or_keyboard(ui, &reset_resp) {
        bus.send(FrontendCommand::CancelQuickAlarm);
    }
}

/// 快捷添加行高：meta 文字盒 + 上下 chip padding
fn quick_row_height(ui: &egui::Ui) -> f32 {
    let font = crate::theme::font_medium(crate::theme::font_size("meta"));
    crate::widgets::text_metrics::height(ui.ctx(), &font, crate::widgets::text_ink::InkKind::Cjk)
        + 2.0 * crate::theme::layout_f32("chip_pad_y")
}

/// 快捷添加行：4 个固定宽度胶囊，间距 8px；宽度按最宽文案现算
fn draw_quick_row(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    bus: &crate::bus::Bus,
    ink: &crate::theme::Ink,
) {
    let font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let label = t(Keys::AlarmQuickAdd);
    let label_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), ink.muted)
        .rect
        .width();
    let label_y = crate::widgets::text_ink::top_for_center(
        ui,
        label,
        &font,
        crate::widgets::text_ink::InkKind::Cjk,
        rect.center().y,
    );
    ui.painter().text(
        egui::pos2(rect.left(), label_y),
        egui::Align2::LEFT_TOP,
        label,
        font.clone(),
        ink.muted,
    );

    let items = crate::pages::quick_alarm_minutes();
    let labels: Vec<String> = items.iter().map(|&minutes| quick_label(minutes)).collect();
    let max_text_w = labels
        .iter()
        .map(|text| {
            ui.painter()
                .layout_no_wrap(text.clone(), font.clone(), ink.body)
                .rect
                .width()
        })
        .fold(0.0_f32, f32::max);
    let mut pad_x = crate::theme::spacing_f32("sm");
    let mut gap = crate::theme::spacing_f32("sm");
    let label_gap = crate::theme::layout_f32("chip_label_gap");
    let start_x = rect.left() + label_w + label_gap;
    // PL038.15：保留原文案与胶囊观感；仅在放不下时依次压缩间距 → padding → 等宽兜底
    let available = (rect.right() - start_x).max(1.0);
    let mut btn_w = max_text_w + 2.0 * pad_x;
    if 4.0 * btn_w + 3.0 * gap > available {
        gap = crate::theme::spacing_f32("xs");
    }
    if 4.0 * btn_w + 3.0 * gap > available {
        pad_x = crate::theme::spacing_f32("xs");
        btn_w = max_text_w + 2.0 * pad_x;
    }
    if 4.0 * btn_w + 3.0 * gap > available {
        btn_w = ((available - 3.0 * gap) / 4.0).max(1.0);
    }
    let mut x = start_x;
    for (i, (&minutes, text)) in items.iter().zip(labels.iter()).enumerate() {
        let cell =
            egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(btn_w, rect.height()));
        let resp = ui
            .interact(
                cell,
                egui::Id::unique(("quick_alarm", i)),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hover = crate::widgets::motion::hover_t(
            ui.ctx(),
            egui::Id::unique(("quick_alarm_hover", i)),
            resp.hovered(),
            crate::theme::motion_ms("card_hover_ms"),
        );
        let radius = egui::epaint::CornerRadius::same((cell.height() / 2.0) as u8);
        ui.painter().rect_filled(
            cell,
            radius,
            crate::widgets::motion::lerp_color(
                crate::theme::card_bg(),
                crate::theme::hover_bg(),
                hover,
            ),
        );
        ui.painter().rect_stroke(
            cell,
            radius,
            egui::Stroke::new(
                1.0,
                crate::widgets::motion::lerp_color(
                    crate::theme::border_color(),
                    crate::theme::border_strong_color(),
                    hover,
                ),
            ),
            egui::StrokeKind::Inside,
        );
        let text_y = crate::widgets::text_ink::top_for_center(
            ui,
            text,
            &font,
            crate::widgets::text_ink::InkKind::Cjk,
            cell.center().y,
        );
        ui.painter().text(
            egui::pos2(cell.center().x, text_y),
            egui::Align2::CENTER_TOP,
            text,
            font.clone(),
            crate::widgets::motion::lerp_color(crate::theme::accent_color(), ink.strong, hover),
        );
        if resp.has_focus() {
            ui.painter().rect_stroke(
                cell.expand(1.0),
                egui::epaint::CornerRadius::same((cell.height() / 2.0) as u8 + 1),
                egui::Stroke::new(
                    crate::theme::layout_f64("alarm_quick_focus_stroke"),
                    ink.knob,
                ),
                egui::StrokeKind::Inside,
            );
        }
        if crate::widgets::interaction::clicked_or_keyboard(ui, &resp) {
            bus.send(FrontendCommand::StartQuickAlarm {
                duration_secs: minutes * 60,
            });
        }
        x += btn_w + gap;
    }
}

/// 闹钟卡子盒：开关 / 时刻 / 标签 / 8 个重复圆按钮 / 删除，全部同一行
struct AlarmRowBoxes {
    switch: egui::Rect,
    time: egui::Rect,
    label: egui::Rect,
    delete: egui::Rect,
    repeats: [egui::Rect; 8],
}

/// 闹钟卡文字/控件尺寸（由字体与 token 量出后传入盒子函数）
struct AlarmRowMetrics {
    time_w: f32,
    time_h: f32,
    switch_w: f32,
    switch_h: f32,
    delete_size: f32,
    label_h: f32,
    label_w: f32,
    label_text: String,
    label_full: String,
    label_truncated: bool,
}

/// 闹钟卡度量：每张卡只测一次，行高与盒子共用；长标签按内容宽截断
fn alarm_row_metrics(
    ui: &egui::Ui,
    alarm: &accel_core::alarm::Alarm,
    max_label_w: f32,
) -> AlarmRowMetrics {
    let time_font = digits::digit_font(crate::theme::font_size("title"));
    let label_font = crate::theme::font_regular(crate::theme::font_size("section"));
    let time_h = crate::widgets::text_metrics::height(
        ui.ctx(),
        &time_font,
        crate::widgets::text_ink::InkKind::Digits,
    );
    let label_h = crate::widgets::text_metrics::height(
        ui.ctx(),
        &label_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    let time_w = digits::text_width(ui.painter(), &alarm.time, &time_font);
    let label_full = crate::i18n::alarm_label(&alarm.label);
    let (label_text, label_truncated) =
        crate::widgets::text_fit::fit(ui, &label_full, &label_font, max_label_w);
    let label_w = ui
        .painter()
        .layout_no_wrap(label_text.clone(), label_font.clone(), egui::Color32::WHITE)
        .rect
        .width();
    AlarmRowMetrics {
        time_w,
        time_h,
        switch_w: switch::width(),
        switch_h: switch::height(),
        delete_size: crate::theme::layout_f32("alarm_row_delete_size"),
        label_h,
        label_w,
        label_text,
        label_full,
        label_truncated,
    }
}

/// 闹钟卡盒子计算（纯函数可测）：第一行标签居中，第二行开关/时刻/8 圆按钮/删除
/// 同一条水平中线；左右由 pad + 子盒宽 + 固定 gap 依次推导
fn alarm_row_boxes(rect: egui::Rect, m: &AlarmRowMetrics) -> AlarmRowBoxes {
    let pad_l = crate::theme::layout_f32("alarm_row_pad_left");
    let pad_r = crate::theme::layout_f32("alarm_row_pad_right");
    let pad_y = crate::theme::layout_f32("alarm_row_pad_y");
    let gap_switch_time = crate::theme::layout_f32("alarm_row_gap_switch_time");
    let gap_time_repeat = crate::theme::layout_f32("alarm_row_gap_time_repeat");
    let gap_rows = crate::theme::layout_f32("alarm_row_gap_rows");
    let gap_label_delete = crate::theme::layout_f32("alarm_row_gap_label_delete");
    let repeat_gap = crate::theme::layout_f32("alarm_repeat_gap");
    let content_left = rect.left() + pad_l;
    let content_right = rect.right() - pad_r;
    let label_box = egui::Rect::from_center_size(
        egui::pos2(
            (content_left + content_right) / 2.0,
            rect.top() + pad_y + m.label_h / 2.0,
        ),
        egui::vec2(m.label_w, m.label_h),
    );
    let main_top = label_box.bottom() + gap_rows;
    // FIX014.13：行高取主行最高盒；开关/删除/圆钮与时刻共用真实主行中线
    let main_h = m.time_h.max(m.switch_h).max(m.delete_size);
    let center_y = main_top + main_h / 2.0;
    let switch_box = egui::Rect::from_center_size(
        egui::pos2(content_left + m.switch_w / 2.0, center_y),
        egui::vec2(m.switch_w, m.switch_h),
    );
    let time_box = egui::Rect::from_center_size(
        egui::pos2(
            switch_box.right() + gap_switch_time + m.time_w / 2.0,
            center_y,
        ),
        egui::vec2(m.time_w, m.time_h),
    );
    let delete_box = egui::Rect::from_center_size(
        egui::pos2(content_right - m.delete_size / 2.0, center_y),
        egui::vec2(m.delete_size, m.delete_size),
    );
    let repeat_left = time_box.right() + gap_time_repeat;
    let repeat_right = (delete_box.left() - gap_label_delete).max(repeat_left);
    let repeat_size = ((repeat_right - repeat_left - 7.0 * repeat_gap) / 8.0).max(0.0);
    let repeats = std::array::from_fn(|i| {
        egui::Rect::from_center_size(
            egui::pos2(
                repeat_left + repeat_size / 2.0 + i as f32 * (repeat_size + repeat_gap),
                center_y,
            ),
            egui::vec2(repeat_size, repeat_size),
        )
    });
    AlarmRowBoxes {
        switch: switch_box,
        time: time_box,
        label: label_box,
        delete: delete_box,
        repeats,
    }
}

/// 闹钟行高：上 pad + 标签行 + 行间 gap + 主行最高盒 + 下 pad
fn row_height_parts(time_h: f32, label_h: f32) -> f32 {
    let main_h = time_h
        .max(switch::height())
        .max(crate::theme::layout_f32("alarm_row_delete_size"));
    2.0 * crate::theme::layout_f32("alarm_row_pad_y")
        + label_h
        + crate::theme::layout_f32("alarm_row_gap_rows")
        + main_h
}

/// 页级一行高（列表跌落门槛与行布局同源）
fn alarm_row_height(ui: &egui::Ui) -> f32 {
    let time_h = crate::widgets::text_metrics::height(
        ui.ctx(),
        &digits::digit_font(crate::theme::font_size("title")),
        crate::widgets::text_ink::InkKind::Digits,
    );
    let label_h = crate::widgets::text_metrics::height(
        ui.ctx(),
        &crate::theme::font_regular(crate::theme::font_size("section")),
        crate::widgets::text_ink::InkKind::Cjk,
    );
    row_height_parts(time_h, label_h)
}

/// 闹钟行：开关 + 时刻 + 标签/重复 + Trash；尺寸统一由同一份 AlarmRowMetrics 提供
fn draw_alarm_row(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    state: &mut crate::bus::UiState,
    bus: &crate::bus::Bus,
    alarm: &accel_core::alarm::Alarm,
    m: &AlarmRowMetrics,
    ink: &crate::theme::Ink,
) {
    let row = ui.interact(
        rect,
        egui::Id::unique(("alarm_row", &alarm.id)),
        egui::Sense::hover(),
    );
    ui.painter().rect_filled(
        rect,
        egui::epaint::CornerRadius::same(crate::theme::radius_px("md") as u8),
        crate::theme::card_bg(),
    );
    ui.painter().rect_stroke(
        rect,
        egui::epaint::CornerRadius::same(crate::theme::radius_px("md") as u8),
        egui::Stroke::new(
            crate::theme::layout_f64("card_border"),
            crate::theme::border_color(),
        ),
        egui::StrokeKind::Inside,
    );

    let time_font = digits::digit_font(crate::theme::font_size("title"));
    let label_font = crate::theme::font_regular(crate::theme::font_size("section"));
    let boxes = alarm_row_boxes(rect, m);

    let sw_rect = boxes.switch;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(sw_rect));
    let sw = switch::show(
        &mut child,
        egui::Id::unique(("alarm_sw", &alarm.id)),
        alarm.enabled,
    );
    if sw {
        bus.send(FrontendCommand::ToggleAlarm(alarm.id.clone()));
    }

    digits::draw_bottom(
        ui.painter(),
        boxes.time.bottom(),
        boxes.time.center().x,
        &alarm.time,
        &time_font,
        if alarm.enabled { ink.strong } else { ink.meta },
    );

    let label_ink = crate::widgets::text_ink::measure(
        ui,
        &m.label_text,
        &label_font,
        crate::widgets::text_ink::InkKind::Cjk,
    );
    ui.painter().text(
        egui::pos2(
            boxes.label.left(),
            label_ink.top_for_bottom(boxes.label.bottom()),
        ),
        egui::Align2::LEFT_TOP,
        &m.label_text,
        label_font,
        if alarm.enabled { ink.strong } else { ink.meta },
    );
    if m.label_truncated {
        row.on_hover_text(&m.label_full);
    }

    // 删除（Trash + 两步确认）
    let del_key = format!("alarm:{}", alarm.id);
    let armed = matches!(&state.armed_delete, Some((k, _)) if *k == del_key);
    let del_rect = boxes.delete;
    let del = ui.interact(
        del_rect,
        egui::Id::unique(("alarm_del", &alarm.id)),
        egui::Sense::click(),
    );
    icons::draw(
        ui.painter(),
        del_rect.center(),
        crate::theme::layout_f32("alarm_row_delete_icon"),
        if armed {
            icons::Icon::Check
        } else {
            icons::Icon::Trash
        },
        if armed || del.hovered() {
            ink.danger
        } else {
            ink.meta
        },
    );
    if del.has_focus() {
        ui.painter().rect_stroke(
            del_rect,
            egui::epaint::CornerRadius::same(
                crate::theme::layout_f32("alarm_delete_focus_radius") as u8
            ),
            egui::Stroke::new(
                crate::theme::layout_f64("alarm_delete_focus_stroke"),
                ink.knob,
            ),
            egui::StrokeKind::Inside,
        );
    }
    let del = del
        .on_hover_text(if armed {
            t(Keys::AlarmDeleteArmed)
        } else {
            t(Keys::AlarmDelete)
        })
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if crate::widgets::interaction::clicked_or_keyboard(ui, &del) {
        if armed {
            bus.send(FrontendCommand::RemoveAlarm(alarm.id.clone()));
            state.armed_delete = None;
        } else {
            state.armed_delete = Some((del_key, std::time::Instant::now()));
        }
    }

    // 重复圆按钮：次（金）/ 周一至周日（语义绿）；点击切换 repeat_days
    // PL038.16：英文按钮特化 10px + Latin 盒；中文仍 meta 12 + CJK
    let (repeat_font, repeat_kind) = match accel_core::i18n::language() {
        Language::ZhCn => (
            crate::theme::font_medium(crate::theme::font_size("meta")),
            crate::widgets::text_ink::InkKind::Cjk,
        ),
        Language::EnUs => (
            crate::theme::font_medium(crate::theme::layout_f32("alarm_repeat_font_size_en")),
            crate::widgets::text_ink::InkKind::Latin,
        ),
    };
    let repeat_labels = [
        t(Keys::AlarmRepeatOnce),
        t(Keys::AlarmRepeatMon),
        t(Keys::AlarmRepeatTue),
        t(Keys::AlarmRepeatWed),
        t(Keys::AlarmRepeatThu),
        t(Keys::AlarmRepeatFri),
        t(Keys::AlarmRepeatSat),
        t(Keys::AlarmRepeatSun),
    ];
    for (i, btn) in boxes.repeats.iter().enumerate() {
        let active = if i == 0 {
            alarm.repeat_days.is_empty()
        } else {
            alarm.repeat_days.contains(&(i as i64 - 1))
        };
        let active_color = if i == 0 {
            crate::theme::accent_color()
        } else {
            ink.success
        };
        let resp = ui
            .interact(
                *btn,
                egui::Id::unique(("alarm_repeat", &alarm.id, i)),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hovered = resp.hovered();
        let fill_t = if active {
            0.20
        } else if hovered {
            0.08
        } else {
            0.0
        };
        let fill =
            crate::widgets::motion::lerp_color(crate::theme::card_bg(), active_color, fill_t);
        let border = if active || hovered {
            active_color
        } else {
            crate::theme::border_color()
        };
        let text_color = if active || hovered {
            active_color
        } else {
            ink.meta
        };
        let radius = btn.width() / 2.0;
        ui.painter().circle_filled(btn.center(), radius, fill);
        ui.painter()
            .circle_stroke(btn.center(), radius, egui::Stroke::new(1.0, border));
        let text_y = crate::widgets::text_ink::top_for_center(
            ui,
            repeat_labels[i],
            &repeat_font,
            repeat_kind,
            btn.center().y,
        );
        ui.painter().text(
            egui::pos2(btn.center().x, text_y),
            egui::Align2::CENTER_TOP,
            repeat_labels[i],
            repeat_font.clone(),
            text_color,
        );
        if resp.has_focus() {
            ui.painter().circle_stroke(
                btn.center(),
                radius + 1.5,
                egui::Stroke::new(
                    crate::theme::layout_f64("alarm_quick_focus_stroke"),
                    ink.knob,
                ),
            );
        }
        if crate::widgets::interaction::clicked_or_keyboard(ui, &resp) {
            let mut days = alarm.repeat_days.clone();
            if i == 0 {
                days.clear();
            } else {
                let day = i as i64 - 1;
                if let Some(pos) = days.iter().position(|d| *d == day) {
                    days.remove(pos);
                } else {
                    days.push(day);
                    days.sort_unstable();
                }
            }
            if days != alarm.repeat_days {
                let mut updated = alarm.clone();
                updated.repeat_days = days;
                bus.send(FrontendCommand::ReplaceAlarm(updated));
            }
        }
    }
}

/// 添加校验错误（PL038：只存类型，文案按当前语言查词条）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlarmAddError {
    BadTime,
    Limit(usize),
    Duplicate,
}

impl AlarmAddError {
    /// 内联短句（中文最长 15 字，英文 ≤4 词）
    pub fn text(self) -> String {
        match self {
            AlarmAddError::BadTime => t(Keys::AlarmErrTime).to_string(),
            AlarmAddError::Limit(max) => fill(t(Keys::AlarmErrLimit), &[("max", &max.to_string())]),
            AlarmAddError::Duplicate => t(Keys::AlarmErrDup).to_string(),
        }
    }
}

/// 添加校验（FIX013.17）：格式 → 上限 → 同时间同标签重复；None=可发送
pub fn alarm_add_error(
    label: &str,
    time: &str,
    alarms: &[accel_core::alarm::Alarm],
    max: usize,
) -> Option<AlarmAddError> {
    if !valid_hhmm(time) {
        return Some(AlarmAddError::BadTime);
    }
    if alarms.len() >= max {
        return Some(AlarmAddError::Limit(max));
    }
    // FIX017.07/FIX018.05：标签 trim/空回退“新闹钟”，时间按 HH:MM 归一后判重
    let label = accel_core::alarm::normalize_alarm_label(label);
    let time_key = accel_core::alarm::parse_alarm_hhmm(time);
    if alarms.iter().any(|a| {
        let same_time = match (time_key, accel_core::alarm::parse_alarm_hhmm(&a.time)) {
            (Some(x), Some(y)) => x == y,
            _ => a.time == time,
        };
        same_time && a.label.trim() == label.as_str()
    }) {
        return Some(AlarmAddError::Duplicate);
    }
    None
}

/// 页脚高度：字段固定盒 + footer_gap + 按钮 + footer_bottom（与倒计时同）
fn footer_height(ui: &egui::Ui) -> f32 {
    let gap = crate::theme::layout_f32("footer_gap");
    crate::widgets::field::fixed_height(ui)
        + gap
        + crate::widgets::primary_button::height(ui)
        + crate::theme::layout_f32("footer_bottom")
}

/// 页脚：标签 + HH:MM + 添加；固定盒布局，错误内联在标签行右端
fn draw_footer(ui: &mut egui::Ui, state: &mut crate::bus::UiState, bus: &crate::bus::Bus) {
    let avail = ui.available_width();
    let gap = crate::theme::layout_f32("footer_gap");
    let button_w = crate::theme::layout_f32("button_width");
    let label_w = (avail - gap) * crate::theme::layout_f64("alarm_footer_label_ratio");
    let time_w = (avail - gap) * crate::theme::layout_f64("alarm_footer_time_ratio");
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut do_add = false;
    let mut edited = false;
    let mut label_resp: Option<egui::Response> = None;
    let mut time_resp: Option<egui::Response> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        label_resp = Some(field::show_fixed(
            ui,
            t(Keys::AlarmFieldLabel),
            t(Keys::AlarmFieldLabelPh),
            &mut state.alarm_draft_label,
            label_w,
        ));
        ui.add_space(gap);
        time_resp = Some(field::show_fixed(
            ui,
            t(Keys::AlarmFieldTime),
            "HH:MM",
            &mut state.alarm_draft_time,
            time_w,
        ));
        edited |= label_resp.as_ref().is_some_and(|r| r.changed())
            || time_resp.as_ref().is_some_and(|r| r.changed());
    });
    if edited {
        state.alarm_draft_error = None;
        state.alarm_pending_add = None;
    }
    // FIX016.25：回车与点「添加」等价；标签框回车时若时间为空先跳焦
    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        if time_resp.as_ref().is_some_and(|r| r.lost_focus()) {
            do_add = true;
        } else if label_resp.as_ref().is_some_and(|r| r.lost_focus()) {
            if state.alarm_draft_time.trim().is_empty() {
                if let Some(resp) = &time_resp {
                    resp.request_focus();
                }
            } else {
                do_add = true;
            }
        }
    }
    ui.add_space(gap);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space((avail - button_w).max(0.0));
        let add = crate::widgets::primary_button::show(ui, t(Keys::AlarmAdd), button_w);
        do_add |= crate::widgets::interaction::clicked_or_keyboard(ui, &add);
    });
    if do_add {
        let max = accel_core::static_config::Static::get()
            .base_i64("max_alarms")
            .max(1) as usize;
        let effective_label = accel_core::alarm::normalize_alarm_label(&state.alarm_draft_label);
        let normalized_time = normalize_alarm_time_input(&state.alarm_draft_time);
        match alarm_add_error(&effective_label, &normalized_time, &state.alarms, max) {
            Some(err) => {
                tracing::warn!("闹钟添加失败: {err:?}");
                state.alarm_draft_error = Some(err);
            }
            None => {
                state.alarm_draft_error = None;
                state.alarm_draft_time = normalized_time.clone();
                // FIX017.07/FIX018.05：发送与 pending 使用同一 fallback 标签
                let label = effective_label;
                // FIX014.13：草稿等 AlarmsChanged 出现同 time+label 后再清
                state.alarm_pending_add = Some((label.clone(), normalized_time.clone()));
                bus.send(FrontendCommand::AddAlarm(accel_core::alarm::AlarmDraft {
                    label,
                    time: normalized_time,
                    sound_type: default_sound_type(),
                    sound_value: default_sound_value(),
                    repeat_days: Vec::new(),
                    enabled: true,
                }));
                state.list_pulse = Some(("alarm".to_string(), std::time::Instant::now()));
            }
        }
    }
    if state.alarm_draft_error.is_some() {
        let font = crate::theme::font_semibold(crate::theme::font_size("meta"));
        let label_font = crate::theme::font_medium(crate::theme::font_size("meta"));
        let label_h = crate::widgets::text_metrics::height(
            ui.ctx(),
            &font,
            crate::widgets::text_ink::InkKind::Cjk,
        );
        let rect = ui.max_rect();
        let err = state
            .alarm_draft_error
            .map(AlarmAddError::text)
            .unwrap_or_else(|| t(Keys::AlarmErrInput).to_string());
        // FIX017.08：只占「时间」标签右侧空间，避免长错误压标签；截断挂 hover
        let time_label_w = ui
            .painter()
            .layout_no_wrap(
                t(Keys::AlarmFieldTime).to_string(),
                label_font,
                crate::theme::ink().muted,
            )
            .rect
            .width();
        let err_max_w = (time_w - time_label_w - gap).max(0.0);
        let (err_text, truncated) = crate::widgets::text_fit::fit(ui, &err, &font, err_max_w);
        let err_w = ui
            .painter()
            .layout_no_wrap(err_text.clone(), font.clone(), crate::theme::ink().danger)
            .rect
            .width();
        let err_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - err_w, rect.top()),
            egui::vec2(err_w, label_h),
        );
        if truncated {
            ui.interact(
                err_rect,
                egui::Id::unique("alarm_footer_error"),
                egui::Sense::hover(),
            )
            .on_hover_text(err);
        }
        let err_ink = crate::widgets::text_ink::measure(
            ui,
            &err_text,
            &font,
            crate::widgets::text_ink::InkKind::Cjk,
        );
        ui.painter().text(
            egui::pos2(rect.right(), err_ink.top_for_bottom(rect.top() + label_h)),
            egui::Align2::RIGHT_TOP,
            err_text,
            font,
            crate::theme::ink().danger,
        );
    }
}

// ===== src/pages/alarm.rs 说明区 =====
// 输入：UiState.alarms + quick_alarm_target + 草稿；输出：快速 hero / 快捷添加 /
//   列表行（标签 + 开关/时刻/8 重复圆钮/Trash）/ Footer
// 逻辑步骤：固定头（hero + 快捷行 + 间隔）→ list_scroll（空态/两行卡）→ 固定 Footer
//   （标签/时间/添加，错误内联）→ StartQuickAlarm、AddAlarm、ToggleAlarm、RemoveAlarm
// 设计理由（PL033）：快捷添加只启动后端内存倒计时，不生成闹钟卡、不进列表；hero
//   三行盒高固定，激活行 = “还剩” + digits 等宽槽数字串（0/1 同槽，秒跳不抖），
//   行盒高仍按原 line2 固定，不按数字字体重算；PL033.10 内容区 7:3 分栏，
//   48×48 重置图标在右列居中，点击 Cancel 清空目标；倒计时到点由后端调度触发，
//   前端只显示 Started/Triggered/Cancelled 回推
// 异常处理：HH:MM 非法/上限/重复显示具体错误；草稿等后端 AlarmsChanged 确认后再清；
//   空列表给虚线空态；倒计时已过期显示 00:00:00；标签超宽省略 + tooltip
// 关联依赖：core::alarm/types/widgets(field/switch/digits/empty/text_ink)；
//   消费方：pages::Pages 抽屉
#[cfg(test)]
mod tests {
    use super::{
        AlarmRowMetrics, alarm_add_error, alarm_row_boxes, format_countdown, hero_columns,
        quick_label_in, remaining_secs, reset_box, row_height_parts, valid_hhmm,
    };

    #[test]
    fn quick_label_format() {
        let zh = accel_core::types::Language::ZhCn;
        let en = accel_core::types::Language::EnUs;
        assert_eq!(quick_label_in(zh, 15), "15分钟");
        assert_eq!(quick_label_in(zh, 30), "30分钟");
        assert_eq!(quick_label_in(zh, 60), "1小时");
        assert_eq!(quick_label_in(zh, 120), "2小时");
        // PL038：英文短文案固定缩写
        assert_eq!(quick_label_in(en, 15), "15 min");
        assert_eq!(quick_label_in(en, 30), "30 min");
        assert_eq!(quick_label_in(en, 60), "1 h");
        assert_eq!(quick_label_in(en, 120), "2 h");
    }

    #[test]
    fn quick_countdown_formats_hms() {
        assert_eq!(format_countdown(15 * 60), "00:15:00");
        assert_eq!(format_countdown(14 * 60 + 59), "00:14:59");
        assert_eq!(format_countdown(61), "00:01:01");
        assert_eq!(format_countdown(3661), "01:01:01");
        assert_eq!(format_countdown(0), "00:00:00");
        assert_eq!(format_countdown(-5), "00:00:00");
    }

    #[test]
    fn quick_countdown_digits_are_fixed_width() {
        // PL033：Hero 数字走 digits 固定槽——1 与 0 同槽宽，秒跳不改变整串宽度
        let ctx = egui::Context::default();
        crate::window::install_fonts(&ctx);
        ctx.begin_pass(egui::RawInput::default());
        let painter = egui::Painter::new(
            ctx,
            egui::LayerId::background(),
            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(200.0, 100.0)),
        );
        let font = crate::widgets::digits::digit_font(crate::theme::font_size("title"));
        let cell = crate::widgets::digits::cell_width(&painter, &font);
        let expected = cell * 6.9; // 6 位数字满槽 + 2 个冒号 0.45 槽
        for sample in ["00:00:00", "01:11:11", "12:34:56", "19:59:59"] {
            let w = crate::widgets::digits::text_width(&painter, sample, &font);
            assert!(
                (w - expected).abs() < 1e-4,
                "{sample} 宽度应固定为 {expected}，实际 {w}"
            );
        }
    }

    #[test]
    fn reset_box_is_centered_in_seven_three_columns() {
        // PL033.10：内容区 7:3 分栏，48×48 图标在右列中心
        let hero = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(350.0, 90.5));
        let content_w = hero.width() - 20.0;
        let (left, right) = hero_columns(hero, 10.0, 7.0, 3.0);
        assert!((left.width() - content_w * 0.7).abs() < 1e-4);
        assert!((right.width() - content_w * 0.3).abs() < 1e-4);
        assert!((left.right() - right.left()).abs() < 1e-4);
        assert!((right.right() - (hero.right() - 10.0)).abs() < 1e-4);
        let reset = reset_box(right, 48.0);
        assert!((reset.center() - right.center()).length() < 1e-4);
        assert!((reset.width() - 48.0).abs() < 1e-4);
        assert!((reset.height() - 48.0).abs() < 1e-4);
    }

    #[test]
    fn alarm_row_boxes_follow_tokens() {
        // PL034：标签单独一行居中；主行 pad 10、gap 10；删除 16；8 圆按钮均分
        let rect = egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::vec2(336.0, 64.5));
        let m = AlarmRowMetrics {
            time_w: 71.0,
            time_h: 19.5,
            switch_w: 36.0,
            switch_h: 20.0,
            delete_size: 16.0,
            label_h: 19.5,
            label_w: 40.0,
            label_text: "起床".to_string(),
            label_full: "起床".to_string(),
            label_truncated: false,
        };
        let boxes = alarm_row_boxes(rect, &m);
        assert!((row_height_parts(19.5, 19.5) - 64.5).abs() < 1e-4);
        assert!((boxes.switch.left() - (rect.left() + 10.0)).abs() < 1e-4);
        assert!((boxes.switch.right() - (rect.left() + 46.0)).abs() < 1e-4);
        assert!((boxes.time.left() - (boxes.switch.right() + 5.0)).abs() < 1e-4);
        assert!((boxes.time.center().y - boxes.switch.center().y).abs() < 1e-4);
        let main_h = 19.5f32.max(20.0).max(16.0);
        let expected_center =
            boxes.label.bottom() + crate::theme::layout_f32("alarm_row_gap_rows") + main_h / 2.0;
        for center_y in [
            boxes.switch.center().y,
            boxes.time.center().y,
            boxes.delete.center().y,
            boxes.repeats[0].center().y,
        ] {
            assert!(
                (center_y - expected_center).abs() < 1e-4,
                "主行盒中线应等于行盒中线"
            );
        }
        assert!((boxes.label.center().x - rect.center().x).abs() < 1e-4);
        assert!((boxes.label.top() - (rect.top() + 10.0)).abs() < 1e-4);
        assert!((boxes.delete.right() - (rect.right() - 10.0)).abs() < 1e-4);
        assert!((boxes.delete.width() - 16.0).abs() < 1e-4);
        assert!((boxes.switch.center().y - boxes.delete.center().y).abs() < 1e-4);
        let repeat_size =
            ((boxes.delete.left() - 5.0 - (boxes.time.right() + 5.0) - 35.0) / 8.0).max(0.0);
        assert!((repeat_size - 17.875).abs() < 1e-4);
        assert!((boxes.repeats[0].left() - (boxes.time.right() + 5.0)).abs() < 1e-4);
        assert!((boxes.repeats[7].right() - (boxes.delete.left() - 5.0)).abs() < 1e-4);
        assert!((boxes.repeats[0].width() - repeat_size).abs() < 1e-4);
        assert!((boxes.repeats[1].left() - (boxes.repeats[0].right() + 5.0)).abs() < 1e-4);
        assert!((boxes.repeats[0].center().y - boxes.switch.center().y).abs() < 1e-4);
    }

    #[test]
    fn quick_remaining_rounds_up_and_clamps() {
        use chrono::TimeZone;
        let now = chrono::Local
            .with_ymd_and_hms(2026, 12, 2, 0, 0, 0)
            .single()
            .expect("本地时间无歧义");
        assert_eq!(
            remaining_secs(now + chrono::Duration::seconds(900), now),
            900,
            "点击瞬间应显示完整时长"
        );
        assert_eq!(
            remaining_secs(now + chrono::Duration::milliseconds(899_001), now),
            900,
            "不足一秒按一秒进位"
        );
        assert_eq!(
            remaining_secs(now + chrono::Duration::milliseconds(899_000), now),
            899
        );
        assert_eq!(
            remaining_secs(now - chrono::Duration::seconds(1), now),
            0,
            "过期不得显示负数"
        );
    }

    #[test]
    fn alarm_add_error_covers_format_limit_and_duplicate() {
        let alarm = accel_core::alarm::Alarm {
            label: "起床".into(),
            time: "07:30".into(),
            sound_type: "preset".into(),
            sound_value: "classic".into(),
            repeat_days: Vec::new(),
            enabled: true,
            id: "a1".into(),
            created_at: "2026-11-22T07:00:00".into(),
        };
        assert!(alarm_add_error("", "9:5", &[], 10).is_some(), "非法格式");
        assert!(
            alarm_add_error("", "07:30", std::slice::from_ref(&alarm), 1).is_some(),
            "达到上限"
        );
        assert!(
            alarm_add_error("起床", "07:30", std::slice::from_ref(&alarm), 10).is_some(),
            "同时间同标签重复"
        );
        assert!(
            alarm_add_error("起床 ", "07:30", std::slice::from_ref(&alarm), 10).is_some(),
            "标签首尾空白应 trim 后判重"
        );
        let mut legacy = alarm.clone();
        legacy.time = "07:30:00".into();
        assert!(
            alarm_add_error("起床", "07:30", &[legacy], 10).is_some(),
            "旧档 HH:MM:SS 应归一为 HH:MM 判重"
        );
        assert!(alarm_add_error("", "07:30", &[], 10).is_none());
        let mut default_label = alarm.clone();
        default_label.label = "新闹钟".into();
        assert!(
            alarm_add_error("   ", "07:30", &[default_label], 10).is_some(),
            "空标签应按“新闹钟”判重"
        );
    }

    #[test]
    fn error_text_fits_time_column_at_min_width() {
        // FIX017.08：310 内容宽下长错误只占「时间」标签右侧，必须截断并补省略号
        let ctx = egui::Context::default();
        crate::window::install_fonts(&ctx);
        ctx.begin_pass(egui::RawInput::default());
        let mut ok = false;
        egui::Area::new(egui::Id::unique("alarm_error_fit")).show(&ctx, |ui| {
            let avail = 310.0;
            let gap = crate::theme::layout_f32("footer_gap");
            let time_w = (avail - gap) * crate::theme::layout_f64("alarm_footer_time_ratio");
            let label_font = crate::theme::font_medium(crate::theme::font_size("meta"));
            let label_w = ui
                .painter()
                .layout_no_wrap("时间".to_string(), label_font, crate::theme::ink().muted)
                .rect
                .width();
            let max_w = (time_w - label_w - gap).max(0.0);
            let font = crate::theme::font_semibold(crate::theme::font_size("meta"));
            let (text, truncated) = crate::widgets::text_fit::fit(
                ui,
                "时间格式应为 HH:MM（00:00–23:59）",
                &font,
                max_w,
            );
            ok = truncated && text.ends_with('…');
        });
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        assert!(ok, "310 宽下长错误应截断并补省略号");
    }

    #[test]
    fn valid_hhmm_matrix() {
        assert!(valid_hhmm("07:30"));
        assert!(valid_hhmm("23:59"));
        assert!(valid_hhmm("00:00"));
        assert!(!valid_hhmm("9:30"));
        assert!(!valid_hhmm("24:00"));
        assert!(!valid_hhmm("07:60"));
        assert!(!valid_hhmm("0730"));
        assert!(!valid_hhmm("07:3"));
        assert!(!valid_hhmm(""));
    }
}
