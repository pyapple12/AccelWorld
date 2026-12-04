//! 应用内 toast 堆叠（PL016.07，审核 #8）：右上角滑入卡片——入场 0.3s
//! ease-out 平移、驻留、末段 0.15s 滑出；错误红缘；主题 token 全源
//! PL017.19：宽 = 视口 <600 ? max(180, 视口 − 2×margin) : 260（toast_width 现算，非硬编码）；
//! 无关闭键，按 TTL 自动消失；标题与正文逐行均为文字盒
//! 替代 egui-notify（其维护线未跟进 egui 0.37——手写零依赖，动画与
//! 零忙转纪律自持）

use crate::bus::Toast;
use crate::widgets::text_ink::{self, InkKind};

/// toast 卡片宽（纯函数）：<600 视口左右各留 margin，宽窗 260；下限 180
pub fn toast_width(viewport_w: f32) -> f32 {
    let breakpoint = crate::theme::layout_f32("toast_w_breakpoint");
    if viewport_w < breakpoint {
        let margin = crate::theme::layout_f32("toast_margin");
        (viewport_w - 2.0 * margin).max(crate::theme::layout_f32("toast_w_min"))
    } else {
        crate::theme::layout_f32("toast_w_max")
    }
}

/// 绘制 toast 堆栈（每帧调用）；存活期自提频重绘（动画 16ms/驻留 0.25s）
pub fn paint(ctx: &egui::Context, toasts: &mut Vec<Toast>, screen: egui::Rect) {
    let ink = crate::theme::ink();
    let ttl = crate::bus::toast_ttl();
    let in_s = (crate::theme::motion_ms("toast_in_ms") / 1000.0).max(0.01);
    let out_s = (crate::theme::motion_ms("toast_out_ms") / 1000.0).max(0.01);
    let reduce = crate::theme::reduce_motion(ctx);
    toasts.retain(|t| t.born.elapsed().as_secs_f32() < ttl.as_secs_f32());
    if toasts.is_empty() {
        return;
    }

    // 提频决策：任一卡在入/出场相位 → 16ms；全部静驻 → 距最近到期 0.25s
    let mut animating = false;
    let mut youngest_alive = f32::INFINITY;
    for t in toasts.iter() {
        let age = t.born.elapsed().as_secs_f32();
        let remain = ttl.as_secs_f32() - age;
        youngest_alive = youngest_alive.min(remain);
        if age < in_s || remain < out_s {
            animating = true;
        }
    }
    let wake = if animating {
        0.016
    } else {
        youngest_alive.min(0.25)
    };
    ctx.request_repaint_after(std::time::Duration::from_secs_f32(wake));

    let width = toast_width(screen.width());
    let margin = crate::theme::layout_f32("toast_margin");
    // FIX011.02：堆叠步距 token 单源（原 80.0 内联魔法数；当前 120 覆盖 5 行卡）
    let step = crate::theme::layout_i64("toast_step") as f32;
    for (i, toast) in toasts.iter().enumerate() {
        let age = toast.born.elapsed().as_secs_f32();
        let remain = ttl.as_secs_f32() - age;
        // 入场右缘外 24px 滑入；末段 0.15s 原路滑出（相位推导，无逐卡状态）
        let slide = if reduce {
            0.0
        } else if age < in_s {
            (1.0 - crate::tools::motion::ease_out_cubic(age / in_s))
                * crate::theme::layout_f32("toast_slide")
        } else if remain < out_s {
            (1.0 - remain / out_s) * crate::theme::layout_f32("toast_slide")
        } else {
            0.0
        };
        let edge = ink.danger;
        // 定位：内容区右上角，上/右各留 margin；入场自右缘外滑入
        let x = screen.right() - margin - width - slide;
        let y = screen.top() + margin + i as f32 * step;
        egui::Area::new(egui::Id::unique(("accel_toast", i)))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(x, y))
            .show(ctx, |ui| {
                let pad_x = crate::theme::layout_f32("toast_pad_x");
                let pad_top = crate::theme::layout_f32("toast_pad_top");
                let pad_bottom = crate::theme::layout_f32("toast_pad_bottom");
                egui::Frame::new()
                    .fill(crate::theme::card_bg())
                    .corner_radius(egui::epaint::CornerRadius::same(
                        crate::theme::radius_px("md") as u8,
                    ))
                    .stroke(egui::Stroke::new(
                        crate::theme::layout_f64("toast_border"),
                        crate::theme::border_color(),
                    ))
                    .inner_margin(egui::Margin {
                        left: pad_x as i8,
                        right: pad_x as i8,
                        top: pad_top as i8,
                        bottom: pad_bottom as i8,
                    })
                    .show(ui, |ui| {
                        let content_w = width - 2.0 * pad_x;
                        let title_font = crate::theme::font_medium(crate::theme::font_size("body"));
                        let body_font = crate::theme::font_regular(crate::theme::font_size("meta"));
                        let title_h = crate::widgets::text_metrics::height(
                            ui.ctx(),
                            &title_font,
                            InkKind::Cjk,
                        );
                        let body_box_h = crate::widgets::text_metrics::height(
                            ui.ctx(),
                            &body_font,
                            InkKind::Cjk,
                        );
                        // 正文先用 egui 断行拿到逐行文本，再逐行建文字盒；
                        // 断行只借 wrap 宽度，最终高度与基线全部走文字盒
                        let mut body_job = egui::text::LayoutJob::default();
                        body_job.wrap.max_width = content_w;
                        // FIX014.2/014.8：长 URL/无空格串也必须按宽断开
                        body_job.wrap.break_anywhere = true;
                        body_job.append(
                            &toast.body,
                            0.0,
                            egui::TextFormat {
                                font_id: body_font.clone(),
                                color: ink.muted,
                                ..Default::default()
                            },
                        );
                        let body_galley = ui.painter().layout_job(body_job);
                        let mut lines: Vec<String> =
                            body_galley.rows.iter().map(|row| row.text()).collect();
                        // FIX014.8：6 行会超过 toast_step=120；最多 5 行并省略
                        if lines.len() > 5 {
                            lines.truncate(5);
                            if let Some(last) = lines.last_mut() {
                                let (fitted, _) =
                                    crate::widgets::text_fit::fit(ui, last, &body_font, content_w);
                                *last = fitted;
                            }
                        }
                        let line_gap = crate::theme::layout_f32("toast_line_gap");
                        let rows = lines.len().max(1) as f32;
                        let body_h = rows * body_box_h + (rows - 1.0) * line_gap;
                        let gap = crate::theme::layout_f32("toast_gap");
                        let content_h = title_h + gap + body_h;
                        let (content, _) = ui.allocate_exact_size(
                            egui::vec2(content_w, content_h),
                            egui::Sense::hover(),
                        );
                        // 左缘色条：裁在卡片圆角内，只覆盖直边段；两端做成小圆帽
                        let edge_w = crate::theme::layout_f32("toast_edge_w");
                        let card_top = content.top() - pad_top;
                        let card_bottom = content.bottom() + pad_bottom;
                        let radius = crate::theme::radius_px("md");
                        ui.painter().rect_filled(
                            egui::Rect::from_min_max(
                                egui::pos2(content.left() - pad_x + 1.0, card_top + radius),
                                egui::pos2(
                                    content.left() - pad_x + 1.0 + edge_w,
                                    card_bottom - radius,
                                ),
                            ),
                            egui::epaint::CornerRadius::same((edge_w / 2.0).max(1.0) as u8),
                            edge,
                        );
                        // 标题文字盒：整宽，盒底对齐
                        let title_box =
                            egui::Rect::from_min_size(content.min, egui::vec2(content_w, title_h));
                        let (title_text, title_truncated) = crate::widgets::text_fit::fit(
                            ui,
                            &toast.title,
                            &title_font,
                            title_box.width(),
                        );
                        let title_ink =
                            text_ink::measure(ui, &title_text, &title_font, InkKind::Cjk);
                        let title_clip = egui::Rect::from_min_max(
                            content.min,
                            egui::pos2(content.right(), content.bottom()),
                        );
                        ui.painter().with_clip_rect(title_clip).text(
                            egui::pos2(
                                title_box.left(),
                                title_ink.top_for_bottom(title_box.bottom()),
                            ),
                            egui::Align2::LEFT_TOP,
                            &title_text,
                            title_font,
                            ink.strong,
                        );
                        if title_truncated {
                            let _ = ui
                                .interact(
                                    title_box,
                                    egui::Id::unique(("toast_title", i)),
                                    egui::Sense::hover(),
                                )
                                .on_hover_text(&toast.title);
                        }
                        // 正文逐行文字盒：盒高统一、行间 line_gap、盒底对齐；
                        // 字墨下探允许画出盒底，不做逐行裁剪
                        let mut line_top = content.top() + title_h + gap;
                        for line in &lines {
                            let line_box = egui::Rect::from_min_size(
                                egui::pos2(content.left(), line_top),
                                egui::vec2(content_w, body_box_h),
                            );
                            let line_ink = text_ink::measure(ui, line, &body_font, InkKind::Cjk);
                            ui.painter().text(
                                egui::pos2(
                                    line_box.left(),
                                    line_ink.top_for_bottom(line_box.bottom()),
                                ),
                                egui::Align2::LEFT_TOP,
                                line,
                                body_font.clone(),
                                ink.muted,
                            );
                            line_top = line_box.bottom() + line_gap;
                        }
                    });
            });
    }
}

// ===== src/widgets/toast.rs 说明区 =====
// 输入：UiState.toasts（drain 入队/修剪）；输出：右上角堆叠卡片绘制 + 提频重绘
// 逻辑步骤：修剪过期（bus drain 已做，此处兜底）→ 提频决策（动画 16ms/驻留
//   0.25s）→ 逐卡 Area 定位绘制（入场/出场滑移按 born 相位推导，无逐卡状态）→
//   标题文字盒（CJK body 16）15.5 + gap 5 + 正文逐行文字盒（meta CJK 11.5）；
//   正文先用 egui wrap 取逐行文本，再逐行按盒底对齐绘制，行间 line_gap 3；
//   卡内上 10 / 下 10 / 左右 12；无关闭键，TTL 5s 自动消失
// 设计理由（PL016.07）：审核建议 egui-notify——其发布线未覆盖 egui 0.37，
//   手写零依赖且动画参数/主题全走 ui.json motion 段（自持纪律）；出场选滑出
//   而非淡出（Frame 无 alpha 管线，滑出同样成立且实现干净）
// 异常处理：空队列零绘制零提频；reduce_motion 直出直隐（PL016.06 开关联动）
// 关联配置：motion.toast_{ttl,in,out}_ms + layout.toast_{step,margin,pad_x,pad_top,
//   pad_bottom,gap,line_gap,edge_w,border,w_breakpoint,w_max,w_min,slide}；
//   消费方：window.rs（每帧调用）
#[cfg(test)]
mod tests {
    use super::toast_width;

    #[test]
    fn toast_width_follows_viewport() {
        assert_eq!(toast_width(900.0), 260.0);
        assert_eq!(toast_width(520.0), 480.0);
        assert_eq!(toast_width(320.0), 280.0);
    }
}
