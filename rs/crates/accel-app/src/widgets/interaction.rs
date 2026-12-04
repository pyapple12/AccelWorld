//! 自绘控件键盘激活（FIX016.25/FIX017.13）：egui 0.37 对聚焦且 `Sense::click`
//! 的控件在 Enter/Space 置 `FAKE_PRIMARY_CLICKED`，`Response::clicked()` 已覆盖键盘；
//! 本入口只做统一语义包装，避免各页重复手写 `key_pressed`。

use egui::{Response, Ui};

/// 自绘控件统一激活入口：点击（含 egui 键盘 fake-click）即激活。
pub fn clicked_or_keyboard(_ui: &Ui, resp: &Response) -> bool {
    resp.clicked()
}

// ===== src/widgets/interaction.rs 说明区 =====
// 输入：Ui + 控件 Response；输出：是否应执行点击动作
// 逻辑步骤：直接读 Response::clicked（egui 0.37 已把聚焦 Enter/Space 合成 primary click）
// 设计理由（FIX017.13）：原手动 consume_key 分支在 clicked 为真时不可达；删除后
//   由 egui 单一来源处理键盘，dock/switch/page_header/快捷胶囊不再各写 key_pressed
// 异常处理：无 panic 面
// 关联依赖：egui Response；消费方：world/countdown/alarm/dock/switch/page_header
#[cfg(test)]
mod tests {
    use egui::{Context, Event, Key, Modifiers, RawInput, Rect, Sense, pos2, vec2};

    #[test]
    fn egui_enter_on_focused_click_widget_is_clicked() {
        // FIX017.13：验证 egui 0.37 的 fake-click 通路——聚焦 + Enter 即 clicked
        let ctx = Context::default();
        let id = egui::Id::unique("kbd_test");
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 80.0));
        let first = RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        ctx.begin_pass(first);
        egui::Area::new(egui::Id::unique("kbd_area")).show(&ctx, |ui| {
            let resp = ui.interact(ui.max_rect(), id, Sense::click());
            resp.request_focus();
        });
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        let mut second = RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        second.events.push(Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        ctx.begin_pass(second);
        let mut clicked = false;
        egui::Area::new(egui::Id::unique("kbd_area")).show(&ctx, |ui| {
            let resp = ui.interact(ui.max_rect(), id, Sense::click());
            clicked = resp.clicked();
        });
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        assert!(clicked, "聚焦 + Enter 应经 fake-click 置 clicked");
    }
}
