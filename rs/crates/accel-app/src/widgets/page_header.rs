//! 抽屉页头（PL017）：高 = page_header_top 20 + 标题盒（CJK 28）27.5 + page_header_bottom 10 = 57.5
//! （text_metrics 现算值，非硬编码）；可选副标题追加 spacing.xs + 副标题盒；右端关闭；返回 true 表示点击关闭。
//! 统一页面名与关闭出口，替代原先“内容即页面、只能点 dock 回时钟”的导航缺口。

use egui::{Align2, Sense, Stroke};

use super::icons::{self, Icon};

/// 绘制页头；标题/副标题按固定底线排版。返回 close 是否被激活。
pub fn show(ui: &mut egui::Ui, title: &str, subtitle: Option<&str>) -> bool {
    let ink = crate::theme::ink();
    let title_font = crate::theme::font_semibold(crate::theme::font_size("title"));
    let sub_font = crate::theme::font_regular(crate::theme::font_size("meta"));
    let gap = crate::theme::spacing_f32("xs");
    let top_pad = crate::theme::layout_f32("page_header_top");
    let bottom_pad = crate::theme::layout_f32("page_header_bottom");
    let text_left = crate::theme::layout_f32("page_header_text_left");
    let close_center_inset = crate::theme::layout_f32("page_header_close_center_inset");
    let close_hit = crate::theme::layout_f32("page_header_close_hit");
    let close_icon = crate::theme::layout_f32("page_header_close_icon");
    let close_radius = crate::theme::layout_f32("page_header_close_radius");
    let focus_stroke = crate::theme::layout_f64("page_header_focus_stroke");
    let rule_h = crate::theme::layout_f32("page_header_rule_h");
    let title_h = super::text_metrics::height(ui.ctx(), &title_font, super::text_ink::InkKind::Cjk);
    let sub_h = super::text_metrics::height(ui.ctx(), &sub_font, super::text_ink::InkKind::Cjk);
    // 标题盒高固定；盒底到横线固定 bottom_pad
    let height =
        top_pad + title_h + if subtitle.is_some() { gap + sub_h } else { 0.0 } + bottom_pad;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());

    // 标题盒顶贴页头盒顶；文字默认盒底对齐
    let title_ink = super::text_ink::measure(ui, title, &title_font, super::text_ink::InkKind::Cjk);
    let title_top = rect.top() + top_pad;
    ui.painter().text(
        egui::pos2(
            rect.left() + text_left,
            title_ink.top_for_bottom(title_top + title_h),
        ),
        Align2::LEFT_TOP,
        title,
        title_font,
        ink.strong,
    );
    if let Some(sub) = subtitle {
        let sub_ink = super::text_ink::measure(ui, sub, &sub_font, super::text_ink::InkKind::Cjk);
        let sub_top = title_top + title_h + gap;
        ui.painter().text(
            egui::pos2(
                rect.left() + text_left,
                sub_ink.top_for_bottom(sub_top + sub_h),
            ),
            Align2::LEFT_TOP,
            sub,
            sub_font,
            ink.muted,
        );
    }

    // 关闭：close_hit 命中域，悬停底 + 焦点环；X 图标 close_icon
    let close_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - close_center_inset, rect.center().y),
        egui::vec2(close_hit, close_hit),
    );
    let resp = ui.interact(
        close_rect,
        egui::Id::unique(("page_close", title)),
        Sense::click(),
    );
    let hover = resp.hovered();
    if hover || resp.has_focus() {
        ui.painter().rect_filled(
            close_rect,
            egui::epaint::CornerRadius::same(close_radius as u8),
            crate::theme::hover_bg(),
        );
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(
            close_rect,
            egui::epaint::CornerRadius::same(close_radius as u8),
            Stroke::new(focus_stroke, ink.knob),
            egui::StrokeKind::Inside,
        );
    }
    icons::draw(
        ui.painter(),
        close_rect.center(),
        close_icon,
        Icon::Close,
        if hover { ink.strong } else { ink.muted },
    );
    let resp = resp
        .on_hover_text("关闭")
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let keyboard = resp.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
    let clicked = resp.clicked() || keyboard;

    // 页头底发丝（结构即信息：页面与内容的分层）
    ui.painter().line_segment(
        [
            egui::pos2(rect.left(), rect.bottom()),
            egui::pos2(rect.right(), rect.bottom()),
        ],
        Stroke::new(rule_h, crate::theme::border_color()),
    );
    clicked
}

// ===== src/widgets/page_header.rs 说明区 =====
// 输入：Ui + 标题/副标题；输出：关闭是否激活（调用方把 current_page 置回 Clock）
// 逻辑步骤：高 = 20 + 27.5 + 10 = 57.5（text_metrics 现算）→ 标题（28/600）/副标题（12）→ 关闭 36px 命中域（X/悬停/
//   焦点环/Enter·Space）→ 底部 1px 发丝
// 设计理由（PL017）：抽屉页原先没有页面名与关闭，用户只能靠 dock 猜；页头把
//   “我在哪/怎么回去”变成结构，而不是 tooltip。关闭键用 Close 而非文本 ×，
//   与矢量图标同语言；焦点环用亮白，避免与金色数据抢含义
// 异常处理：无 panic 面；标题宽度超出时由 egui 裁剪，调用方保证短标题
// 关联依赖：theme/icons；消费方：pages::Pages 抽屉总装
