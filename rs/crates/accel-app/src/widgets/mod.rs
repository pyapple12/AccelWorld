//! 自绘控件总装（PL017：实心主题控件套件）
//! digits/icons/dock/page_header/field/switch/empty/rate_strip/slider/toast/
//! box_stack/interaction/list_scroll/motion/primary_button/ring_glow/scroll_kit/
//! text_fit/text_ink/text_metrics/tooltip

pub mod box_stack;
pub mod digits;
pub mod dock;
pub mod empty;
pub mod field;
pub mod icons;
pub mod interaction;
pub mod list_scroll;
pub mod motion;
pub mod page_header;
pub mod primary_button;
pub mod rate_strip;
pub mod ring_glow;
pub mod scroll_kit;
pub mod slider;
pub mod star_glow;
pub mod switch;
pub mod text_fit;
pub mod text_ink;
pub mod text_metrics;
pub mod toast;
pub mod tooltip;

// ===== src/widgets/mod.rs 说明区 =====
// PL017 套件：dock（悬浮带标签导航）/page_header（抽屉页头）/field（label+输入+焦点环）/
//   switch（语义绿开关）/empty（空态）/rate_strip（360px 短倍率条）/box_stack（盒游标）/
//   interaction（键盘激活）/list_scroll（共享列表滚动）/motion（动效）/primary_button/
//   ring_glow（星盘光晕）/
//   scroll_kit/text_fit/text_ink/text_metrics/tooltip；沿用 digits/icons/slider/toast；
//   FIX013.19 删除 select/chip/icon_button/spinner
// 自绘圆弧留边纪律延续：可见图形四周 ≥1px 透明边距（2026-09-12 定案）
// 消费方：pages/*/window.rs
