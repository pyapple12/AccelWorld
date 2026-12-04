//! 自绘控件键盘激活（FIX016.25）：指针点击之外补 Enter/Space；
//! 仅对已有/新增焦点环的控件使用，FIX013.36 已豁免的搜索行等不接入。

use egui::{Key, Modifiers, Response, Ui};

/// 激活判定纯函数（单测用）：点击或“已聚焦 + Enter/Space”
fn is_activate(clicked: bool, focused: bool, enter: bool, space: bool) -> bool {
    clicked || (focused && (enter || space))
}

/// 自绘控件统一激活入口：聚焦时消费 Enter/Space，避免同帧触发页面滚动
pub fn clicked_or_keyboard(ui: &Ui, resp: &Response) -> bool {
    if resp.clicked() {
        return true;
    }
    if !resp.has_focus() {
        return false;
    }
    let (enter, space) = ui.ctx().input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::Enter),
            i.consume_key(Modifiers::NONE, Key::Space),
        )
    });
    is_activate(false, true, enter, space)
}

// ===== src/widgets/interaction.rs 说明区 =====
// 输入：Ui + 控件 Response；输出：是否应执行点击动作
// 逻辑步骤：指针 clicked 直接放行 → 未聚焦返回 false → 聚焦时消费 Enter/Space
// 设计理由：主按钮/pin/删除等自绘控件原只判指针，键盘焦点环存在但无激活；
//   统一入口避免各页重复实现，同时不改变 FIX013.36 已豁免控件的行为
// 异常处理：无 panic 面；未聚焦不消费按键
// 关联依赖：egui Response/InputState；消费方：primary_button、world、countdown、alarm
#[cfg(test)]
mod tests {
    use super::is_activate;

    #[test]
    fn activation_matrix() {
        assert!(is_activate(true, false, false, false), "点击应激活");
        assert!(is_activate(false, true, true, false), "聚焦 + Enter 应激活");
        assert!(is_activate(false, true, false, true), "聚焦 + Space 应激活");
        assert!(!is_activate(false, false, true, true), "未聚焦按键不激活");
        assert!(!is_activate(false, true, false, false), "聚焦无按键不激活");
    }
}
