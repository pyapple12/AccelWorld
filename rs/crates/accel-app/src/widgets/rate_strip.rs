//! 短倍率条（PL023 盒子版）：360px 居中、6px 轨、1×/365× 端标、整数 1–365 档；
//! 轨道下附「现实 1 天 = 加速 N 天」量化行。
//! 固定盒：高 = max(标签 CJK meta 11.5, body Latin 12.5) + rate_label_track_gap 5 + rate_track_box 24 +
//! rate_track_ticks_gap 5 + 端标 meta Latin 10.0 + rate_ticks_quant_gap 5 + 量化 meta CJK 11.5 = 73.0
//! （text_metrics 现算值，非硬编码）；拖动 SetRate、松手/点击 ApplyRate，
//! 键盘方向键 400ms 去抖后 ApplyRate（FIX013.34）。

use egui::{Align2, Rect, Sense, Stroke};

use super::slider::{rate_to_ratio, ratio_to_rate};
use super::text_ink::{self, InkKind};
use super::text_metrics;
use crate::i18n::{Keys, fill as fill_text, t};

/// 倍率条总高：由字体组合表与实际字体盒型计算（MiSans 文本用 Cjk/Latin，
/// 不再把 MiSans 的 ×/数字套到 Barlow Digits 盒型上）
pub fn height(ctx: &egui::Context) -> f32 {
    let label_row_h = text_metrics::height(
        ctx,
        &crate::theme::font_medium(crate::theme::font_size("meta")),
        InkKind::Cjk,
    )
    .max(text_metrics::height(
        ctx,
        &crate::theme::font_medium(crate::theme::font_size("body")),
        InkKind::Latin,
    ));
    let tick_row_h = text_metrics::height(
        ctx,
        &crate::theme::font_regular(crate::theme::font_size("meta")),
        InkKind::Latin,
    );
    let quant_row_h = text_metrics::height(
        ctx,
        &crate::theme::font_regular(crate::theme::font_size("meta")),
        InkKind::Cjk,
    );
    label_row_h
        + crate::theme::layout_f32("rate_label_track_gap")
        + crate::theme::layout_f32("rate_track_box")
        + crate::theme::layout_f32("rate_track_ticks_gap")
        + tick_row_h
        + crate::theme::layout_f32("rate_ticks_quant_gap")
        + quant_row_h
}

/// 绘制倍率条并写回 rate；内部四个固定盒，不随断点缩放
pub fn show(
    ui: &mut egui::Ui,
    min: f64,
    max: f64,
    rate: &mut f64,
    mut on_change: impl FnMut(f64),
    mut on_commit: impl FnMut(f64),
) {
    let ink = crate::theme::ink();
    let width_max = crate::theme::layout_f32("rate_width_max");
    let width_min = crate::theme::layout_f32("rate_width_min");
    let available = ui.available_width();
    // 抽屉动画早期可用宽可小于下限：取可用宽而非钳到 220，避免横向溢出
    let width = if available < width_min {
        available.max(0.0)
    } else {
        available.clamp(width_min, width_max)
    };
    let track_box_h = crate::theme::layout_f32("rate_track_box");
    let track_thickness = crate::theme::layout_f32("rate_track");
    let label_track_gap = crate::theme::layout_f32("rate_label_track_gap");
    let track_ticks_gap = crate::theme::layout_f32("rate_track_ticks_gap");
    let ticks_quant_gap = crate::theme::layout_f32("rate_ticks_quant_gap");
    let tick_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let tick_row_h = text_metrics::height(ui.ctx(), &tick_font, InkKind::Latin);
    let total_h = height(ui.ctx());
    let (outer, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), total_h), Sense::hover());
    let inner = Rect::from_min_size(
        egui::pos2(outer.center().x - width / 2.0, outer.top()),
        egui::vec2(width, total_h),
    );
    let label_row_h = text_metrics::height(
        ui.ctx(),
        &crate::theme::font_medium(crate::theme::font_size("meta")),
        InkKind::Cjk,
    )
    .max(text_metrics::height(
        ui.ctx(),
        &crate::theme::font_medium(crate::theme::font_size("body")),
        InkKind::Latin,
    ));
    let label_row_bottom = inner.top() + label_row_h;
    let label_font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let label = t(Keys::CommonRate);
    let label_ink = text_ink::measure(ui, label, &label_font, InkKind::Cjk);
    crate::layout_probe::text(
        ui,
        "rate.label",
        label,
        &label_font,
        InkKind::Cjk,
        egui::pos2(inner.left(), label_ink.top_for_bottom(label_row_bottom)),
        Align2::LEFT_TOP,
    );
    crate::text_probe::boxed_line(
        ui,
        "rate.label",
        label,
        &label_font,
        InkKind::Cjk,
        egui::pos2(inner.left(), label_ink.top_for_bottom(label_row_bottom)),
        Align2::LEFT_TOP,
        label_row_bottom,
    );
    ui.painter().text(
        egui::pos2(inner.left(), label_ink.top_for_bottom(label_row_bottom)),
        Align2::LEFT_TOP,
        label,
        label_font,
        ink.muted,
    );
    let rate_font = crate::theme::font_medium(crate::theme::font_size("body"));
    let rate_text = format!("×{rate:.0}");
    let rate_ink = text_ink::measure(ui, &rate_text, &rate_font, InkKind::Latin);
    crate::layout_probe::text(
        ui,
        "rate.value",
        &rate_text,
        &rate_font,
        InkKind::Latin,
        egui::pos2(inner.right(), rate_ink.top_for_bottom(label_row_bottom)),
        Align2::RIGHT_TOP,
    );
    crate::text_probe::boxed_line(
        ui,
        "rate.value",
        &rate_text,
        &rate_font,
        InkKind::Latin,
        egui::pos2(inner.right(), rate_ink.top_for_bottom(label_row_bottom)),
        Align2::RIGHT_TOP,
        label_row_bottom,
    );
    ui.painter().text(
        egui::pos2(inner.right(), rate_ink.top_for_bottom(label_row_bottom)),
        Align2::RIGHT_TOP,
        rate_text,
        rate_font,
        crate::theme::accent_color(),
    );

    let track_box_top = label_row_bottom + label_track_gap;
    let track_y = track_box_top + (track_box_h - track_thickness) / 2.0;
    let track = Rect::from_min_max(
        egui::pos2(inner.left(), track_y),
        egui::pos2(inner.right(), track_y + track_thickness),
    );
    crate::layout_probe::rect(ui, "rate.track", track);
    let hit = track.expand2(egui::vec2(0.0, crate::theme::layout_f32("rate_hit_pad_y")));
    let resp = ui.interact(hit, egui::Id::unique("rate_strip"), Sense::click_and_drag());
    let commit_id = resp.id.with("kbd_commit");
    let mut changed = None;
    let mut key_stepped = false;
    if (resp.dragged() || resp.clicked())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        ui.memory_mut(|m| m.data.remove::<f64>(commit_id));
        let ratio = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
        let new_rate = ratio_to_rate(ratio, min, max);
        if (new_rate - *rate).abs() > f64::EPSILON {
            *rate = new_rate;
            changed = Some(new_rate);
        }
    }
    if resp.has_focus() {
        let step = ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) {
                Some(-1.0)
            } else if i.key_pressed(egui::Key::ArrowRight) {
                Some(1.0)
            } else {
                None
            }
        });
        if let Some(d) = step {
            // 步长 token 单源（FIX013.18）；倍率域只收整数档
            let step = accel_core::static_config::Static::get()
                .base_f64("rate_step")
                .max(1.0);
            let new_rate = (*rate + d * step).round().clamp(min, max);
            if (new_rate - *rate).abs() > f64::EPSILON {
                *rate = new_rate;
                changed = Some(new_rate);
                key_stepped = true;
            }
        }
    }
    if let Some(r) = changed {
        on_change(r);
    }
    // 键盘步进去抖落盘（FIX013.34/FIX016.15：时长读 motion.rate_key_commit_ms）
    let now = ui.ctx().input(|i| i.time);
    let commit_ms = crate::theme::motion_ms("rate_key_commit_ms").max(1.0);
    if key_stepped {
        ui.memory_mut(|m| m.data.insert_temp(commit_id, now));
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(commit_ms as u64));
    } else if let Some(last_step) = ui.memory(|m| m.data.get_temp::<f64>(commit_id)) {
        if key_commit_due(last_step, now, commit_ms as f64 / 1000.0) {
            ui.memory_mut(|m| m.data.remove::<f64>(commit_id));
            on_commit(*rate);
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(commit_ms as u64));
        }
    }
    if resp.drag_stopped() || resp.clicked() {
        ui.memory_mut(|m| m.data.remove::<f64>(commit_id));
        on_commit(*rate);
    }

    let ratio = rate_to_ratio(*rate, min, max) as f32;
    ui.painter().rect_filled(
        track,
        egui::epaint::CornerRadius::same((track_thickness / 2.0).round() as u8),
        crate::theme::border_strong_color(),
    );
    let knob_x = track.left() + track.width() * ratio;
    let fill = Rect::from_min_max(
        track.left_top(),
        egui::pos2(
            knob_x.max(track.left() + track_thickness / 2.0),
            track.bottom(),
        ),
    );
    ui.painter().rect_filled(
        fill,
        egui::epaint::CornerRadius::same((track_thickness / 2.0).round() as u8),
        crate::theme::accent_color(),
    );
    let knob_t = crate::widgets::motion::anim(
        ui.ctx(),
        egui::Id::unique("rate_knob_hover"),
        if resp.hovered() || resp.dragged() {
            1.0
        } else {
            0.0
        },
        crate::theme::motion_ms("slider_hover_ms"),
    );
    let knob_r = crate::theme::layout_f32("rate_knob_r_base")
        + knob_t
            * (crate::theme::layout_f32("rate_knob_r_hover")
                - crate::theme::layout_f32("rate_knob_r_base"));
    ui.painter()
        .circle_filled(egui::pos2(knob_x, track.center().y), knob_r, ink.knob);
    ui.painter().circle_stroke(
        egui::pos2(knob_x, track.center().y),
        knob_r,
        Stroke::new(crate::theme::layout_f64("rate_knob_border"), ink.meta),
    );
    if resp.has_focus() {
        ui.painter().rect_stroke(
            hit.expand(crate::theme::layout_f64("rate_focus_expand")),
            egui::epaint::CornerRadius::same(crate::theme::layout_f32("rate_focus_radius") as u8),
            Stroke::new(crate::theme::layout_f64("rate_focus_stroke"), ink.knob),
            egui::StrokeKind::Inside,
        );
    }
    let tick_row_bottom = track_box_top + track_box_h + track_ticks_gap + tick_row_h;
    let tick1_ink = text_ink::measure(ui, "1×", &tick_font, InkKind::Latin);
    crate::layout_probe::text(
        ui,
        "rate.tick1",
        "1×",
        &tick_font,
        InkKind::Latin,
        egui::pos2(inner.left(), tick1_ink.top_for_bottom(tick_row_bottom)),
        Align2::LEFT_TOP,
    );
    crate::text_probe::boxed_line(
        ui,
        "rate.tick1",
        "1×",
        &tick_font,
        InkKind::Latin,
        egui::pos2(inner.left(), tick1_ink.top_for_bottom(tick_row_bottom)),
        Align2::LEFT_TOP,
        tick_row_bottom,
    );
    ui.painter().text(
        egui::pos2(inner.left(), tick1_ink.top_for_bottom(tick_row_bottom)),
        Align2::LEFT_TOP,
        "1×",
        tick_font.clone(),
        ink.meta,
    );
    let tick_max_text = format!("{max:.0}×");
    let tick_max_ink = text_ink::measure(ui, &tick_max_text, &tick_font, InkKind::Latin);
    crate::layout_probe::text(
        ui,
        "rate.tickmax",
        &tick_max_text,
        &tick_font,
        InkKind::Latin,
        egui::pos2(inner.right(), tick_max_ink.top_for_bottom(tick_row_bottom)),
        Align2::RIGHT_TOP,
    );
    crate::text_probe::boxed_line(
        ui,
        "rate.tickmax",
        &tick_max_text,
        &tick_font,
        InkKind::Latin,
        egui::pos2(inner.right(), tick_max_ink.top_for_bottom(tick_row_bottom)),
        Align2::RIGHT_TOP,
        tick_row_bottom,
    );
    ui.painter().text(
        egui::pos2(inner.right(), tick_max_ink.top_for_bottom(tick_row_bottom)),
        Align2::RIGHT_TOP,
        tick_max_text,
        tick_font,
        ink.meta,
    );
    let quant_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let quant_ink = text_ink::measure(ui, t(Keys::CommonReal), &quant_font, InkKind::Cjk);
    let quant_row_h = text_metrics::height(ui.ctx(), &quant_font, InkKind::Cjk);
    let quant_row_bottom = tick_row_bottom + ticks_quant_gap + quant_row_h;
    let year_days = accel_core::static_config::Static::get().base_f64("days_per_year");
    let quant_text = if (*rate - year_days).abs() < 0.5 {
        t(Keys::RateQuantYear).to_string()
    } else {
        fill_text(t(Keys::RateQuant), &[("rate", &format!("{rate:.0}"))])
    };
    crate::layout_probe::text(
        ui,
        "rate.quant",
        &quant_text,
        &quant_font,
        InkKind::Cjk,
        egui::pos2(inner.center().x, quant_ink.top_for_bottom(quant_row_bottom)),
        Align2::CENTER_TOP,
    );
    crate::text_probe::boxed_line(
        ui,
        "rate.quant",
        &quant_text,
        &quant_font,
        InkKind::Cjk,
        egui::pos2(inner.center().x, quant_ink.top_for_bottom(quant_row_bottom)),
        Align2::CENTER_TOP,
        quant_row_bottom,
    );
    ui.painter().text(
        egui::pos2(inner.center().x, quant_ink.top_for_bottom(quant_row_bottom)),
        Align2::CENTER_TOP,
        quant_text,
        quant_font,
        ink.muted,
    );
}

/// 键盘落盘去抖（纯函数）：最后步进后满 commit_s 返回 true
fn key_commit_due(last_step_s: f64, now_s: f64, commit_s: f64) -> bool {
    now_s - last_step_s >= commit_s
}

// ===== src/widgets/rate_strip.rs 说明区 =====
// 输入：Ui + min/max/rate + change/commit 回调；输出：倍率条（拖拽/点击/方向键）
// 逻辑步骤：固定 360px 居中 → 标签行 max(11.5, 12.5)=12.5（倍率/×N 盒底）→ 5 → 轨道盒 24（6px 轨居中）
//   → 5 → 端标行 10.0（数字）→ 5 → 量化行 11.5（中文）；合计 73.0（text_metrics 现算）
//   交互比例→整数档，拖动 on_change/松手 on_commit；键盘方向键按 rate_step 步进，400ms 无新步进后 on_commit
// 设计理由（PL023）：四个固定盒，不随断点缩放；轨/端标/量化行都是盒子；金只做数据
// 异常处理：max<=min 时 rate_to_ratio 返 0、ratio_to_rate 返 min；键步长 token 非法时钳 1
// 关联依赖：slider(rate_to_ratio/ratio_to_rate)/text_ink/theme；消费方：pages/clock

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_commit_uses_configured_window() {
        // FIX013.34/FIX016.15：0.399s 不提交，0.400s 恰提交；阈值由调用方传入
        assert!(!key_commit_due(10.0, 10.399, 0.4));
        assert!(key_commit_due(10.0, 10.400, 0.4));
        assert!(!key_commit_due(10.0, 10.249, 0.25));
        assert!(key_commit_due(10.0, 10.250, 0.25));
    }

    #[test]
    fn height_matches_fixed_boxes() {
        let got = height(&egui::Context::default());
        assert!((got - 73.0).abs() < 1e-6, "got {got}");
    }
}
