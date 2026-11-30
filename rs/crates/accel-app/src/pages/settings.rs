//! 设置页（PL017/PL032）：取消整页滚动；按块盒子化。组内 10px、组间 20px；
//! 主题/开关/关于行取最高盒并按盒中线对齐；关于保留 20/600 标题 + 2px 横线。

use crate::bus::{Bus, UiState};
use crate::widgets::text_ink::InkKind;
use crate::widgets::{field, switch};
use accel_core::types::FrontendCommand;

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
    let about_row_h = body_h.max(meta_h);
    let version_row_h = body_h.max(meta_digit_h);
    let switch_row_h = body_h.max(switch::height());
    let about_block_h = section_h + row_gap + rule_h;
    let field_h = field::fixed_height(ui);
    let brand_h = meta_h;

    // 页头横线到主题块 20px；内容区顶已有 drawer_content_pad_top
    let top_extra = (group_gap - crate::theme::layout_f32("drawer_content_pad_top")).max(0.0);
    ui.add_space(top_extra);
    // PL032：取消整页滚动；普通内容溢出按用户要求不另做处理，尾签越界由 Ui 裁掉
    let mut stack = crate::widgets::box_stack::BoxStack::new(ui);

    // 主题块：主题盒 / 子夜星图盒，取高者，盒中线对齐
    let rect = stack.next_with_gap(ui, theme_row_h, group_gap);
    row_box(ui, rect, "主题", "子夜星图（深色）", &ink, InkKind::Cjk);

    // 减少动效块：标题盒 / 开关盒，取高者，盒中线对齐
    let rect = stack.next_with_gap(ui, switch_row_h, group_gap);
    let clicked = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            switch_row(
                ui,
                rect,
                "减少动效",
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
                "使用代理服务器",
                "settings_weather_use_proxy",
                state.prefs.weather_use_proxy,
                &ink,
            )
        })
        .inner;
    if toggled {
        state.prefs.weather_use_proxy = !state.prefs.weather_use_proxy;
        bus.send(FrontendCommand::SetWeatherProxy {
            enabled: state.prefs.weather_use_proxy,
            server: state.prefs.weather_proxy.clone(),
        });
    }
    // 代理服务器字段内部已是 label 盒 + 5 + 输入盒；与开关行间隔 10
    let proxy_enabled = state.prefs.weather_use_proxy;
    let rect = stack.next_with_gap(ui, field_h, group_gap);
    let proxy_resp = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            if !proxy_enabled {
                ui.disable();
            }
            ui.set_opacity(if proxy_enabled { 1.0 } else { 0.45 });
            field::show_fixed(
                ui,
                "代理服务器",
                "留空=跟随系统代理",
                &mut state.prefs.weather_proxy,
                rect.width(),
            )
        })
        .inner;
    // 单行 TextEdit 回车先 surrender_focus，同帧 has_focus 已 false；
    // 用 lost_focus 才能收到回车提交（与倒计时/世界页同款）
    if proxy_enabled && proxy_resp.lost_focus() {
        bus.send(FrontendCommand::SetWeatherProxy {
            enabled: state.prefs.weather_use_proxy,
            server: state.prefs.weather_proxy.clone(),
        });
    }

    // 关于：标题盒 + 10 + 2px 横线；横线到版本 10
    let rect = stack.next(ui, about_block_h);
    section_title(ui, rect, "关于", rule_h, &ink);
    let rows = [
        (
            "版本",
            accel_core::static_config::Static::get()
                .version()
                .to_string(),
            InkKind::Digits,
        ),
        ("数据来源", "Open-Meteo".to_string(), InkKind::Cjk),
        (
            "字体",
            "MiSans / Barlow Medium (OFL)".to_string(),
            InkKind::Cjk,
        ),
    ];
    let mut last_row = egui::Rect::NOTHING;
    for (label, value, kind) in rows {
        let row_h = if kind == InkKind::Digits {
            version_row_h
        } else {
            about_row_h
        };
        let rect = stack.next(ui, row_h);
        row_box(ui, rect, label, &value, &ink, kind);
        last_row = rect;
    }

    // 天宫时计块：距抽屉底 20px；与上一行浮动间隔最小 20px；
    // 空间不足时落到最小间隔；超出抽屉内容底则被 Ui 裁掉，不穿过面板
    let brand_bottom = ui.max_rect().bottom() - group_gap;
    let brand_top = (last_row.bottom() + group_gap).max(brand_bottom - brand_h);
    let brand_rect = egui::Rect::from_min_size(
        egui::pos2(last_row.left(), brand_top),
        egui::vec2(last_row.width(), brand_h),
    );
    let _ = ui.allocate_rect(brand_rect, egui::Sense::hover());
    let brand_ink =
        crate::widgets::text_ink::measure(ui, "天宫时计 · 子夜星图", &meta_font, InkKind::Cjk);
    // 由 Pages 的抽屉正文统一裁剪：超出抽屉内容底在边界处消失，不穿过面板
    ui.painter().text(
        egui::pos2(
            brand_rect.right(),
            brand_ink.top_for_bottom(brand_rect.bottom()),
        ),
        egui::Align2::RIGHT_TOP,
        "天宫时计 · 子夜星图",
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

/// 只读行盒：左标签、右值各自成盒；行高由调用方取最高盒，两个盒按中线对齐
fn row_box(
    ui: &egui::Ui,
    rect: egui::Rect,
    label: &str,
    value: &str,
    ink: &crate::theme::Ink,
    value_kind: InkKind,
) {
    let painter = ui.painter().with_clip_rect(rect);
    let label_font = crate::theme::font_regular(crate::theme::font_size("body"));
    let value_font = crate::theme::font_regular(crate::theme::font_size("meta"));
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

// ===== src/pages/settings.rs 说明区 =====
// 输入：UiState（reduce_motion / weather 代理偏好）；输出：UI 偏好与 SetWeatherProxy 命令
// 逻辑步骤：页头横线 20 → 主题块 → 20 → 减少动效块 → 20 → 代理开关行 → 10 →
//   代理字段（label 5 输入）→ 20 → 关于标题 10 + 2px 横线 → 10 → 版本/数据来源/字体
//   → 浮动间隔（最小 20）→ 天宫时计块（右对齐，距抽屉底 20）
// 设计理由（PL017/PL032）：设置页与其余抽屉页同构；PL032 按块盒子化——每行取最高盒、
//   盒中线对齐；组内 10、组间 20；关于保留 20/600 + 2px 横线；数据来源去掉图标与括号；
//   字体值英文用半角 (OFL)，避免全角 ） 的 8px 右侧留白；代理字段随开关置灰；
//   开关行整行不可点；天气/设置取消滚动，普通内容溢出不另处理；尾签超出抽屉底裁掉
// 异常处理：无 panic 面；版本经 Static 单源；正文越界由 Pages 统一裁剪
// 关联依赖：theme/widgets(switch/field)；消费方：pages::Pages::ui
