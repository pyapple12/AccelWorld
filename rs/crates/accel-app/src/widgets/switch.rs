//! 胶囊开关（PL017 复用件，PL032 重制）：36×20；轨道 1px 描边，旋钮 14 带下投影；
//! on 走语义绿、off 走弱轨；位置为主信号，颜色为辅助（不靠颜色单独传义）。
//! 供闹钟行与设置页共用。

use egui::{Sense, Stroke};

/// 开关本体尺寸（36×20，命中域同尺寸；桌面鼠标足够）
/// 开关宽（layout.switch_w）
pub fn width() -> f32 {
    crate::theme::layout_f32("switch_w")
}

/// 开关高（layout.switch_h）
pub fn height() -> f32 {
    crate::theme::layout_f32("switch_h")
}

/// 绘制开关；返回是否被激活（指针点击或键盘 Enter/Space）。
pub fn show(ui: &mut egui::Ui, id: egui::Id, on: bool) -> bool {
    let ink = crate::theme::ink();
    let (w, h) = (width(), height());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let reduce = crate::theme::reduce_motion(ui.ctx());
    let anim = if reduce {
        if on { 1.0 } else { 0.0 }
    } else {
        ui.ctx().animate_value_with_time(
            id,
            if on { 1.0 } else { 0.0 },
            (crate::theme::motion_ms("switch_ms") / 1000.0).max(0.001),
        )
    };
    let track = if on {
        crate::theme::success_color()
    } else {
        crate::theme::track_color()
    };
    let hovered = resp.hovered();
    let track = if hovered {
        track.gamma_multiply(1.12)
    } else {
        track
    };
    let radius = egui::epaint::CornerRadius::same((h / 2.0) as u8);
    ui.painter().rect_filled(rect, radius, track);
    let border = crate::theme::layout_f32("switch_track_border");
    let border_color = if hovered {
        crate::theme::border_strong_color()
    } else if on {
        crate::theme::success_color().gamma_multiply(0.72)
    } else {
        crate::theme::border_color()
    };
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(border, border_color),
        egui::StrokeKind::Inside,
    );
    let pad = crate::theme::layout_f32("switch_knob_pad");
    let knob_r = (h - pad * 2.0) / 2.0;
    let travel = (w - pad * 2.0 - knob_r * 2.0).max(0.0);
    let knob_x = rect.left() + pad + knob_r + anim * travel;
    // 先画下移 1px 的暗圈当投影，再画实心旋钮
    ui.painter().circle_filled(
        egui::pos2(knob_x, rect.center().y + 1.0),
        knob_r + 0.5,
        egui::Color32::from_black_alpha(70),
    );
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), knob_r, ink.knob);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            egui::epaint::CornerRadius::same((h / 2.0) as u8 + 2),
            Stroke::new(1.5, ink.knob),
            egui::StrokeKind::Inside,
        );
    }
    let keyboard = resp.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
    let activated = resp.clicked() || keyboard;
    let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    activated
}

// ===== src/widgets/switch.rs 说明区 =====
// 输入：Ui + 稳定 Id + on；输出：点击 Response
// 逻辑步骤：36×20 命中 → 0.1s 动效（reduce 直取终态）→ 轨道填充 + 1px 内描边
//   → 14px 旋钮 + 下投影（左/右为主信号）→ 焦点环 → 指针对
// 设计理由（PL017/PL032）：原闹钟开关内联且 on=品牌金，与“金=数据”冲突；抽件后闹钟/
//   设置共用，on 改语义绿、位置仍独立可读；PL032 参考 Collection canvas-ui SwitchRow
//   与 game-hud .toggle，缩小旋钮、补轨道描边和投影，轨道留白更接近成熟开关
// 异常处理：无 panic 面；Id 由调用方按行稳定生成
// 关联依赖：theme(success/track/border/knob/reduce)、layout(switch_w/h/knob_pad/track_border)；
//   消费方：pages/alarm、pages/settings
