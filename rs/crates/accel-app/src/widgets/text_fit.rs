//! 按宽截断单行文字（FIX013.31/32）：线性累加 glyph advance，超宽补省略号；
//! 多行/异常字体回退旧逐字符算法。供 weather/countdown/world/alarm 共用。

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
    let full = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE);
    if full.rect.width() <= max_w {
        return (text.to_owned(), false);
    }
    let ell_w = width("…");
    // FIX015.19：盒宽连一个省略号都放不下时返回空串，不得输出超宽「…」
    if ell_w >= max_w {
        return (String::new(), true);
    }
    // FIX016.29：单行 galley 的 glyph advance 线性累加；异常字体/多行回退旧算法
    let chars = text.chars().count();
    if full.rows.len() != 1 || full.rows[0].glyphs.len() != chars {
        return fit_quadratic(ui, text, font, max_w);
    }
    let limit = max_w - ell_w;
    let mut acc = 0.0;
    let mut out = String::new();
    for (ch, glyph) in text.chars().zip(full.rows[0].glyphs.iter()) {
        if acc + glyph.advance_width > limit {
            break;
        }
        acc += glyph.advance_width;
        out.push(ch);
    }
    out.push('…');
    (out, true)
}

/// 旧逐字符测量算法（多行/字体 glyph 与字符不一一对应时回退）
fn fit_quadratic(ui: &egui::Ui, text: &str, font: &egui::FontId, max_w: f32) -> (String, bool) {
    let width = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::WHITE)
            .rect
            .width()
    };
    let ell_w = width("…");
    if width(text) <= max_w {
        return (text.to_owned(), false);
    }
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
    use super::{fit, fit_quadratic};

    fn fit_in_ui(text: &str, max_w: f32) -> (String, bool) {
        run_fit(text, max_w, false)
    }

    fn fit_in_ui_slow(text: &str, max_w: f32) -> (String, bool) {
        run_fit(text, max_w, true)
    }

    fn run_fit(text: &str, max_w: f32, slow: bool) -> (String, bool) {
        let ctx = egui::Context::default();
        crate::window::install_fonts(&ctx);
        ctx.begin_pass(egui::RawInput::default());
        let mut got = None;
        egui::Area::new(egui::Id::unique("text_fit_test")).show(&ctx, |ui| {
            let font = egui::FontId::proportional(12.0);
            got = Some(if slow {
                fit_quadratic(ui, text, &font, max_w)
            } else {
                fit(ui, text, &font, max_w)
            });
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

    #[test]
    fn linear_fit_matches_quadratic() {
        // FIX016.29：除极窄/空串外，线性算法与旧逐字符算法逐字一致
        for (text, max_w) in [
            ("abcdef", 10.0),
            ("项目发布倒计时目标", 40.0),
            ("MiSans Barlow 12345", 25.0),
            ("上海 · 东京 · 伦敦", 32.0),
            ("a", 100.0),
            ("短", 8.0),
        ] {
            assert_eq!(
                fit_in_ui(text, max_w),
                fit_in_ui_slow(text, max_w),
                "text={text:?} max_w={max_w}"
            );
        }
    }
}

// ===== src/widgets/text_fit.rs 说明区 =====
// 输入：Ui、原文本、字体、可用宽；输出：(截断文本, 是否截断)
// 逻辑步骤：整串先量宽 → 未超宽原样返回 → 单行 glyph advance 线性累加
//   （多行/异常字体回退逐字符），留出「…」宽 → 补省略号
// 设计理由：FIX013.31/32 四页长文本缺陷共用一套算法；按字符切保证 CJK UTF-8 边界安全
// 异常处理：空串返回空；max_w ≤ 0 时返回空串并标记截断；无 panic 面
// 关联配置：调用方传入各自盒宽；消费方：pages/weather、pages/countdown、
//   pages/world、pages/alarm、widgets/toast
