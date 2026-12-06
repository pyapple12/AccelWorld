//! 设置页（PL017/PL032）：取消整页滚动；按块盒子化。组内 10px、组间 20px；
//! 主题/开关/关于行取最高盒并按盒中线对齐；关于保留 20/600 标题 + 2px 横线。

use crate::bus::{Bus, UiState};
use crate::i18n::{Keys, t};
use crate::widgets::text_ink::InkKind;
use crate::widgets::{field, switch};
use accel_core::types::FrontendCommand;
use accel_core::types::LanguageMode;

/// 设置页跌落所需实测块高与 token（每次布局现测，不写死阈值）
#[derive(Clone, Copy)]
struct SettingsLayoutMetrics {
    top_extra: f32,
    row_gap: f32,
    group_gap: f32,
    rule_h: f32,
    theme_h: f32,
    language_h: f32,
    switch_h: f32,
    field_h: f32,
    about_title_h: f32,
    version_h: f32,
    source_h: f32,
    font_h: f32,
    brand_h: f32,
    bottom_gap: f32,
    brand_gap_max: f32,
    brand_gap_min: f32,
    brand_gap_step: f32,
}

impl SettingsLayoutMetrics {
    /// 当前档位成本：顶部 + 块 + 间隔 + 尾签 + 底距
    fn cost(&self, about_title: bool, source: bool, font: bool, brand_gap: f32) -> f32 {
        debug_assert!(!font || source, "字体行必须跟数据来源一起出现");
        let mut total = self.top_extra
            + self.theme_h
            + self.group_gap
            + self.language_h
            + self.group_gap
            + self.switch_h
            + self.group_gap
            + self.switch_h
            + self.row_gap
            + self.field_h
            + self.group_gap;
        if about_title {
            total += self.about_title_h + self.row_gap;
        }
        total += self.rule_h + self.row_gap + self.version_h;
        if source {
            total += self.row_gap + self.source_h;
        }
        if font {
            total += self.row_gap + self.font_h;
        }
        total + brand_gap + self.brand_h + self.bottom_gap
    }
}

/// 设置页跌落结果：关于标题/数据来源/字体是否显示，尾签前最小间隔
#[derive(Clone, Copy, Debug, PartialEq)]
struct SettingsLayoutPlan {
    show_about_title: bool,
    show_source: bool,
    show_font: bool,
    brand_gap: f32,
}

/// 高度不足时按：关于标题 → 字体 → 数据来源 → 尾签间隔 20→10 逐档跌落
fn plan_settings_layout(viewport_h: f32, m: &SettingsLayoutMetrics) -> SettingsLayoutPlan {
    // FIX014.11：token 损坏为 0/负值时直接落最低档，禁止 release 死循环
    if m.brand_gap_step <= 0.0 {
        return SettingsLayoutPlan {
            show_about_title: false,
            show_source: false,
            show_font: false,
            brand_gap: m.brand_gap_min,
        };
    }
    for (about_title, source, font) in [
        (true, true, true),
        (false, true, true),
        (false, true, false),
        (false, false, false),
    ] {
        if m.cost(about_title, source, font, m.brand_gap_max) <= viewport_h {
            return SettingsLayoutPlan {
                show_about_title: about_title,
                show_source: source,
                show_font: font,
                brand_gap: m.brand_gap_max,
            };
        }
    }
    let mut gap = m.brand_gap_max - m.brand_gap_step;
    while gap >= m.brand_gap_min {
        if m.cost(false, false, false, gap) <= viewport_h {
            return SettingsLayoutPlan {
                show_about_title: false,
                show_source: false,
                show_font: false,
                brand_gap: gap,
            };
        }
        gap -= m.brand_gap_step;
    }
    SettingsLayoutPlan {
        show_about_title: false,
        show_source: false,
        show_font: false,
        brand_gap: m.brand_gap_min,
    }
}

/// 设置页正文（页头由 pages::Pages 统一绘制）
pub fn ui(ui: &mut egui::Ui, state: &mut UiState, bus: &Bus) {
    let ink = crate::theme::ink();
    // 盒高查 font_profile（不是当前字符串）
    let section_font = crate::theme::font_semibold(crate::theme::font_size("section"));
    let meta_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let body_font = crate::theme::font_regular(crate::theme::font_size("body"));
    let section_h = crate::widgets::text_metrics::height(ui.ctx(), &section_font, InkKind::Cjk);
    let meta_h = crate::widgets::text_metrics::height(ui.ctx(), &meta_font, InkKind::Cjk);
    let meta_digit_h = crate::widgets::text_metrics::height(ui.ctx(), &meta_font, InkKind::Digits);
    let body_h = crate::widgets::text_metrics::height(ui.ctx(), &body_font, InkKind::Cjk);

    // 组内 10px；组间 20px；关于横线 2px
    let row_gap = crate::widgets::box_stack::gap();
    let group_gap = crate::theme::layout_f32("page_box_gap");
    let rule_h = crate::theme::layout_f32("settings_rule_h");
    let theme_row_h = body_h.max(meta_h);
    let source_row_h = body_h.max(meta_h);
    let font_row_h = body_h.max(meta_h);
    let version_row_h = body_h.max(meta_digit_h);
    // 开关行高只取文字布局盒；36×20 开关垂直居中，允许上下溢出，不裁切
    let switch_row_h = body_h;
    let field_h = field::fixed_height(ui);
    let brand_h = meta_h;
    let top_extra = (group_gap - crate::theme::layout_f32("drawer_content_pad_top")).max(0.0);
    let layout_metrics = SettingsLayoutMetrics {
        top_extra,
        row_gap,
        group_gap,
        rule_h,
        theme_h: theme_row_h,
        language_h: theme_row_h,
        switch_h: switch_row_h,
        field_h,
        about_title_h: section_h,
        version_h: version_row_h,
        source_h: source_row_h,
        font_h: font_row_h,
        brand_h,
        bottom_gap: group_gap,
        brand_gap_max: group_gap,
        brand_gap_min: row_gap,
        brand_gap_step: crate::theme::layout_f32("settings_degrade_gap_step"),
    };
    let plan = plan_settings_layout(ui.available_height(), &layout_metrics);
    let about_block_h = if plan.show_about_title {
        section_h + row_gap + rule_h
    } else {
        rule_h
    };
    ui.add_space(top_extra);
    // PL032：无滚动；高度不足按关于标题 → 字体 → 数据来源 → 尾签间隔 20→10 跌落
    let mut stack = crate::widgets::box_stack::BoxStack::new(ui);

    // 主题块：主题盒 / 子夜星图盒，取高者，盒中线对齐
    let rect = stack.next_with_gap(ui, theme_row_h, group_gap);
    row_box(
        ui,
        rect,
        t(Keys::SettingsTheme),
        t(Keys::SettingsThemeValue),
        &ink,
    );

    // 语言块（PL038.14）：系统 / 中文 / 英文三按钮，选中亮起；经总线落盘
    let rect = stack.next_with_gap(ui, theme_row_h, group_gap);
    if let Some(mode) = language_row(ui, rect, state, &ink) {
        bus.send(FrontendCommand::SetLanguage(mode));
    }

    // 减少动效块：标题盒 / 开关盒，取高者，盒中线对齐
    let rect = stack.next_with_gap(ui, switch_row_h, group_gap);
    let clicked = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            switch_row(
                ui,
                rect,
                t(Keys::SettingsReduceMotion),
                "settings_reduce_motion",
                state.reduce_motion,
                &ink,
            )
        })
        .inner;
    if clicked {
        state.reduce_motion = !state.reduce_motion;
    }

    // 使用代理服务器块第一行：标题盒 / 开关盒，取高者，盒中线对齐
    let rect = stack.next(ui, switch_row_h);
    let toggled = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            switch_row(
                ui,
                rect,
                t(Keys::SettingsProxy),
                "settings_weather_use_proxy",
                state.proxy_draft.enabled,
                &ink,
            )
        })
        .inner;
    if toggled {
        state.proxy_draft.enabled = !state.proxy_draft.enabled;
        state.proxy_draft.dirty = true;
        bus.send(FrontendCommand::SetWeatherProxy {
            enabled: state.proxy_draft.enabled,
            server: state.proxy_draft.server.clone(),
        });
    }
    // 代理服务器字段内部已是 label 盒 + 5 + 输入盒；与开关行间隔 10
    let proxy_enabled = state.proxy_draft.enabled;
    let rect = stack.next_with_gap(ui, field_h, group_gap);
    let proxy_resp = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            if !proxy_enabled {
                ui.disable();
            }
            ui.set_opacity(if proxy_enabled { 1.0 } else { 0.45 });
            field::show_fixed(
                ui,
                t(Keys::SettingsProxyServer),
                t(Keys::SettingsProxyPh),
                &mut state.proxy_draft.server,
                rect.width(),
            )
        })
        .inner;
    // 单行 TextEdit 回车先 surrender_focus，同帧 has_focus 已 false；
    // 用 lost_focus 才能收到回车提交（与倒计时/世界页同款）
    if proxy_resp.changed() {
        state.proxy_draft.dirty = true;
    }
    if proxy_enabled && proxy_resp.lost_focus() {
        state.proxy_draft.dirty = true;
        bus.send(FrontendCommand::SetWeatherProxy {
            enabled: state.proxy_draft.enabled,
            server: state.proxy_draft.server.clone(),
        });
    }

    // 关于：标题盒 + 10 + 2px 横线；无标题时只剩横线
    let rect = stack.next(ui, about_block_h);
    if plan.show_about_title {
        section_title(ui, rect, t(Keys::SettingsAbout), rule_h, &ink);
    } else {
        let offset = collapsed_rule_offset(ui, section_h + row_gap);
        section_rule(ui, rect, rule_h, offset);
    }
    let rect = stack.next(ui, version_row_h);
    let version = accel_core::static_config::Static::get()
        .version()
        .to_string();
    row_box(ui, rect, t(Keys::SettingsVersion), &version, &ink);
    let mut last_row = rect;
    if plan.show_source {
        let rect = stack.next(ui, source_row_h);
        row_box(ui, rect, t(Keys::SettingsSource), "Open-Meteo", &ink);
        last_row = rect;
    }
    if plan.show_font {
        let rect = stack.next(ui, font_row_h);
        row_box(
            ui,
            rect,
            t(Keys::SettingsFont),
            "MiSans / Barlow Medium (OFL)",
            &ink,
        );
        last_row = rect;
    }

    // 天宫时计块：距抽屉底 20px；与上一行浮动间隔按跌落档位（20→10）
    let brand_bottom = ui.max_rect().bottom() - group_gap;
    let brand_top = (last_row.bottom() + plan.brand_gap).max(brand_bottom - brand_h);
    let brand_rect = egui::Rect::from_min_size(
        egui::pos2(last_row.left(), brand_top),
        egui::vec2(last_row.width(), brand_h),
    );
    let _ = ui.allocate_rect(brand_rect, egui::Sense::hover());
    let brand = t(Keys::SettingsBrand);
    let brand_ink = crate::widgets::text_ink::measure(ui, brand, &meta_font, InkKind::Cjk);
    // 由 Pages 的抽屉正文统一裁剪：超出抽屉内容底在边界处消失，不穿过面板
    ui.painter().text(
        egui::pos2(
            brand_rect.right(),
            brand_ink.top_for_bottom(brand_rect.bottom()),
        ),
        egui::Align2::RIGHT_TOP,
        brand,
        meta_font,
        ink.meta,
    );
}

/// 关于标题盒：标题文字盒 + 10px + 2px 通栏横线
fn section_title(
    ui: &egui::Ui,
    rect: egui::Rect,
    title: &str,
    rule_h: f32,
    ink: &crate::theme::Ink,
) {
    let section_font = crate::theme::font_semibold(crate::theme::font_size("section"));
    let section_h = crate::widgets::text_metrics::height(ui.ctx(), &section_font, InkKind::Cjk);
    let title_box = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), section_h));
    let title_ink = crate::widgets::text_ink::measure(ui, title, &section_font, InkKind::Cjk);
    ui.painter().text(
        egui::pos2(
            title_box.left(),
            title_ink.top_for_bottom(title_box.bottom()),
        ),
        egui::Align2::LEFT_TOP,
        title,
        section_font,
        ink.strong,
    );
    let line = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.bottom() - rule_h),
        egui::vec2(rect.width(), rule_h),
    );
    ui.painter().rect_filled(
        line,
        egui::epaint::CornerRadius::ZERO,
        crate::theme::border_color(),
    );
}

/// 删除“关于”后横线顶部相位修正：保持与完整档相同的物理相位
fn collapsed_rule_offset(ui: &egui::Ui, natural: f32) -> f32 {
    let ppp = ui.ctx().pixels_per_point();
    if ppp <= 0.0 {
        return 0.0;
    }
    let phase = (natural * ppp).fract();
    (phase - phase.round()) / ppp
}

/// 关于横线盒：无标题时只画 2px 通栏横线，顶部按相位修正
fn section_rule(ui: &egui::Ui, rect: egui::Rect, rule_h: f32, offset: f32) {
    let line = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.top() + offset),
        egui::vec2(rect.width(), rule_h),
    );
    ui.painter().rect_filled(
        line,
        egui::epaint::CornerRadius::ZERO,
        crate::theme::border_color(),
    );
}

/// 只读行盒：左标签、右值各自成盒；行高由调用方取最高盒，两个盒按中线对齐
fn row_box(ui: &egui::Ui, rect: egui::Rect, label: &str, value: &str, ink: &crate::theme::Ink) {
    // PL038.14：文字盒不是裁切边界；不加行盒 clip，英文 g/p/y 下探允许画出盒底
    let painter = ui.painter();
    let label_font = crate::theme::font_regular(crate::theme::font_size("body"));
    let value_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let value_kind = crate::widgets::text_metrics::kind_for(&value_font, value);
    let label_h = crate::widgets::text_metrics::height(ui.ctx(), &label_font, InkKind::Cjk);
    let value_h = crate::widgets::text_metrics::height(ui.ctx(), &value_font, value_kind);
    let label_bottom = rect.center().y + label_h / 2.0;
    let value_bottom = rect.center().y + value_h / 2.0;
    let label_ink = crate::widgets::text_ink::measure(ui, label, &label_font, InkKind::Cjk);
    painter.text(
        egui::pos2(rect.left(), label_ink.top_for_bottom(label_bottom)),
        egui::Align2::LEFT_TOP,
        label,
        label_font,
        ink.body,
    );
    let value_ink = crate::widgets::text_ink::measure(ui, value, &value_font, value_kind);
    painter.text(
        egui::pos2(rect.right(), value_ink.top_for_bottom(value_bottom)),
        egui::Align2::RIGHT_TOP,
        value,
        value_font,
        ink.muted,
    );
}

/// 语言行（PL038.14）：左“语言”，右三枚分段按钮（系统 / 中文 / 英文；
/// 英文界面 SYS / CN / EN）；选中项亮起；点击返回要切换的模式。
fn language_row(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    state: &UiState,
    ink: &crate::theme::Ink,
) -> Option<LanguageMode> {
    let label_font = crate::theme::font_regular(crate::theme::font_size("body"));
    let btn_font = crate::theme::font_medium(crate::theme::font_size("meta"));
    let label = t(Keys::SettingsLanguage);
    let label_ink = crate::widgets::text_ink::measure(ui, label, &label_font, InkKind::Cjk);
    let label_bottom = rect.center().y + label_ink.h / 2.0;
    ui.painter().text(
        egui::pos2(rect.left(), label_ink.top_for_bottom(label_bottom)),
        egui::Align2::LEFT_TOP,
        label,
        label_font.clone(),
        ink.body,
    );

    let options = [
        (LanguageMode::System, t(Keys::SettingsLanguageSystem)),
        (LanguageMode::ZhCn, t(Keys::SettingsLanguageZh)),
        (LanguageMode::EnUs, t(Keys::SettingsLanguageEn)),
    ];
    let pad_x = crate::theme::spacing_f32("sm");
    let gap = crate::theme::spacing_f32("xs");
    let btn_h = crate::widgets::text_metrics::height(ui.ctx(), &btn_font, InkKind::Cjk) + 2.0 * gap;
    let max_text_w = options
        .iter()
        .map(|(_, text)| {
            ui.painter()
                .layout_no_wrap(text.to_string(), btn_font.clone(), ink.body)
                .rect
                .width()
        })
        .fold(0.0_f32, f32::max);
    let label_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), label_font.clone(), ink.body)
        .rect
        .width();
    let group_w = 3.0 * (max_text_w + 2.0 * pad_x) + 2.0 * gap;
    let group_left = (rect.right() - group_w).max(rect.left() + label_w + gap);
    let btn_w = ((rect.right() - group_left - 2.0 * gap) / 3.0).max(1.0);
    let btn_top = rect.center().y - btn_h / 2.0;
    let accent = crate::theme::accent_color();
    let mut clicked = None;
    for (i, (mode, text)) in options.iter().enumerate() {
        let cell = egui::Rect::from_min_size(
            egui::pos2(group_left + i as f32 * (btn_w + gap), btn_top),
            egui::vec2(btn_w, btn_h),
        );
        let selected = state.prefs.language_mode == *mode;
        let resp = ui
            .interact(
                cell,
                egui::Id::unique(("settings_language", mode.as_str())),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hover = resp.hovered() || resp.has_focus();
        let fill = if selected {
            crate::theme::with_alpha(accent, 30)
        } else if hover {
            crate::theme::hover_bg()
        } else {
            egui::Color32::TRANSPARENT
        };
        if fill != egui::Color32::TRANSPARENT {
            ui.painter().rect_filled(
                cell,
                egui::epaint::CornerRadius::same((btn_h / 2.0) as u8),
                fill,
            );
        }
        ui.painter().rect_stroke(
            cell,
            egui::epaint::CornerRadius::same((btn_h / 2.0) as u8),
            egui::Stroke::new(
                1.0,
                if selected {
                    accent
                } else if hover {
                    crate::theme::border_strong_color()
                } else {
                    crate::theme::border_color()
                },
            ),
            egui::StrokeKind::Inside,
        );
        let color = if selected {
            accent
        } else if hover {
            ink.body
        } else {
            ink.muted
        };
        let text_y = crate::widgets::text_ink::top_for_center(
            ui,
            text,
            &btn_font,
            InkKind::Cjk,
            cell.center().y,
        );
        ui.painter().text(
            egui::pos2(cell.center().x, text_y),
            egui::Align2::CENTER_TOP,
            text,
            btn_font.clone(),
            color,
        );
        if crate::widgets::interaction::clicked_or_keyboard(ui, &resp) {
            clicked = Some(*mode);
        }
    }
    clicked
}

/// 单行开关行：左侧标题盒、右侧开关盒，盒中线对齐；只有开关本体可点
fn switch_row(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    title: &str,
    id: &str,
    value: bool,
    ink: &crate::theme::Ink,
) -> bool {
    let title_font = crate::theme::font_medium(crate::theme::font_size("body"));
    let title_h = crate::widgets::text_metrics::height(ui.ctx(), &title_font, InkKind::Cjk);
    let title_ink = crate::widgets::text_ink::measure(ui, title, &title_font, InkKind::Cjk);
    let title_bottom = rect.center().y + title_h / 2.0;
    ui.painter().text(
        egui::pos2(rect.left(), title_ink.top_for_bottom(title_bottom)),
        egui::Align2::LEFT_TOP,
        title,
        title_font,
        ink.body,
    );
    let sw_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - switch::width() / 2.0, rect.center().y),
        egui::vec2(switch::width(), switch::height()),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(sw_rect));
    switch::show(&mut child, egui::Id::unique(id), value)
}

#[cfg(test)]
mod tests {
    use super::{SettingsLayoutMetrics, plan_settings_layout};

    /// 合成块高（测试夹具；实现不依赖这些数值）
    fn metrics() -> SettingsLayoutMetrics {
        SettingsLayoutMetrics {
            top_extra: 1.0,
            row_gap: 2.0,
            group_gap: 4.0,
            rule_h: 1.0,
            theme_h: 3.0,
            language_h: 3.0,
            switch_h: 4.0,
            field_h: 5.0,
            about_title_h: 6.0,
            version_h: 3.0,
            source_h: 3.0,
            font_h: 3.0,
            brand_h: 2.0,
            bottom_gap: 4.0,
            brand_gap_max: 4.0,
            brand_gap_min: 2.0,
            brand_gap_step: 1.0,
        }
    }

    #[test]
    fn zero_step_falls_back_to_min_gap() {
        // FIX014.11：token 损坏为 0 时直接最低档，不进入死循环
        let mut m = metrics();
        m.brand_gap_step = 0.0;
        let p = plan_settings_layout(0.0, &m);
        assert!(!p.show_about_title);
        assert!(!p.show_source);
        assert!(!p.show_font);
        assert_eq!(p.brand_gap, m.brand_gap_min);
    }

    #[test]
    fn full_layout_fits_first() {
        let m = metrics();
        let p = plan_settings_layout(m.cost(true, true, true, m.brand_gap_max), &m);
        assert!(p.show_about_title);
        assert!(p.show_source);
        assert!(p.show_font);
        assert_eq!(p.brand_gap, m.brand_gap_max);
    }

    #[test]
    fn drops_about_title_then_font_then_source() {
        let m = metrics();
        let no_title = m.cost(false, true, true, m.brand_gap_max);
        let p = plan_settings_layout(no_title, &m);
        assert!(!p.show_about_title);
        assert!(p.show_source);
        assert!(p.show_font);

        let no_font = m.cost(false, true, false, m.brand_gap_max);
        let p = plan_settings_layout(no_font, &m);
        assert!(!p.show_about_title);
        assert!(!p.show_font);
        assert!(p.show_source);

        let no_source = m.cost(false, false, false, m.brand_gap_max);
        let p = plan_settings_layout(no_source, &m);
        assert!(!p.show_about_title);
        assert!(!p.show_font);
        assert!(!p.show_source);
        assert_eq!(p.brand_gap, m.brand_gap_max);
    }

    #[test]
    fn final_brand_gap_descends_to_min() {
        let m = metrics();
        let at_20 = m.cost(false, false, false, m.brand_gap_max);
        let p = plan_settings_layout(at_20 - 0.1, &m);
        assert_eq!(p.brand_gap, m.brand_gap_max - m.brand_gap_step);

        let at_min = m.cost(false, false, false, m.brand_gap_min);
        let p = plan_settings_layout(at_min, &m);
        assert_eq!(p.brand_gap, m.brand_gap_min);

        let below = plan_settings_layout(at_min - 0.1, &m);
        assert_eq!(below.brand_gap, m.brand_gap_min);
        assert!(!below.show_source);
        assert!(!below.show_font);
    }
}

// ===== src/pages/settings.rs 说明区 =====
// 输入：UiState（reduce_motion / weather 代理偏好 / 语言）；输出：UI 偏好、SetWeatherProxy / SetLanguage 命令
// 逻辑步骤：页头横线 20 → 主题块 → 20 → 语言行 → 20 → 减少动效块 → 20 → 代理开关行 → 10 →
//   代理字段（label 5 输入）→ 20 → 关于标题 10 + 2px 横线 → 10 → 版本/数据来源/字体
//   → 浮动间隔（最小 20；最后一档 20→10）→ 天宫时计块（右对齐，距抽屉底 20）
// 设计理由（PL017/PL032）：设置页与其余抽屉页同构；PL032 按块盒子化——每行取最高盒、
//   盒中线对齐；组内 10、组间 20；关于保留 20/600 + 2px 横线；数据来源去掉图标与括号；
//   字体值英文用半角 (OFL)，避免全角 ） 的 8px 右侧留白；代理字段随开关置灰；
//   开关行整行不可点；高度不足按关于标题 → 字体 → 数据来源 → 尾签间隔 20→10 跌落
// 异常处理：无 panic 面；版本经 Static 单源；正文越界由 Pages 统一裁剪
// 关联依赖：theme/widgets(switch/field)；消费方：pages::Pages::ui
