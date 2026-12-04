//! 按宽截断单行文字（FIX013.31/32）：逐字符试排，超宽补省略号；返回是否截断。
//! 供 weather/countdown/world/alarm 共用，避免各自复制同一算法。

/// 按 max_w 截断并补「…」；返回值第二位表示是否发生截断（hover 全文的门控）
pub fn fit(ui: &egui::Ui, text: &str, font: &egui::FontId, max_w: f32) -> (String, bool) {
    if text.is_empty() {
        return (String::new(), false);
    }
    // FIX014.21：零/负宽盒不返回“…”造成溢出
    if max_w <= 0.0 {
        return (String::new(), true);
    }
    let width = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::WHITE)
            .rect
            .width()
    };
    if width(text) <= max_w {
        return (text.to_owned(), false);
    }
    let ell_w = width("…");
    // FIX015.19：盒宽连一个省略号都放不下时返回空串，不得输出超宽「…」
    if ell_w >= max_w {
        return (String::new(), true);
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut probe = out.clone();
        probe.push(ch);
        if width(&probe) + ell_w > max_w {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    (out, true)
}

#[cfg(test)]
mod tests {
    use super::fit;

    fn fit_in_ui(text: &str, max_w: f32) -> (String, bool) {
        let ctx = egui::Context::default();
        crate::window::install_fonts(&ctx);
        ctx.begin_pass(egui::RawInput::default());
        let mut got = None;
        egui::Area::new(egui::Id::unique("text_fit_test")).show(&ctx, |ui| {
            got = Some(fit(ui, text, &egui::FontId::proportional(12.0), max_w));
        });
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        got.expect("一帧应执行")
    }

    #[test]
    fn narrower_than_ellipsis_returns_empty() {
        // FIX015.19：盒宽连一个省略号都放不下时返回空串
        let (text, truncated) = fit_in_ui("abcdef", 1.0);
        assert!(text.is_empty(), "极窄盒不得输出超宽省略号");
        assert!(truncated);
    }
}

// ===== src/widgets/text_fit.rs 说明区 =====
// 输入：Ui、原文本、字体、可用宽；输出：(截断文本, 是否截断)
// 逻辑步骤：整串先量宽 → 未超宽原样返回 → 逐字符试排，留出「…」宽 → 补省略号
// 设计理由：FIX013.31/32 三处长文本缺陷共用一套算法；按字符切保证 CJK UTF-8 边界安全
// 异常处理：空串返回空；max_w ≤ 0 时返回空串并标记截断；无 panic 面
// 关联配置：调用方传入各自盒宽；消费方：pages/weather、pages/countdown、pages/world、pages/alarm
