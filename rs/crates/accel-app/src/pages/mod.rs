//! 页面模块总装（UIR4：星盘主仪恒驻 home + 非时钟页右侧仪器抽屉）
//! Pages 容器 + 五页实体（各页 impl Page 在各页文件，本文件只做容器与装配）

use accel_core::types::FrontendCommand;

use crate::bus::{Bus, PageId, ProxyDraft, UiState};
use crate::i18n::{Keys, t as tr};

// 页面子模块（各页 impl Page 在本文件内通过 include 的子模块实体落地）
pub mod alarm;
pub mod clock;
pub mod countdown;
pub mod ime_sim;
pub mod settings;
pub mod weather;
pub mod world;

/// 页面 trait（z.plan PL014·A 定案：各页自持临时输入态，持久态在后端）
/// ui 挂根 Ui；ctx 经 ui.ctx() 另取
/// FIX006.2：命令出口传 `&Bus`（页面经 bus.send 走 CmdQueue 待发队列，满载不丢命令）
pub trait Page {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut UiState, bus: &Bus);
}

/// 页面容器（current + 五页 struct）
pub struct Pages {
    pub current: PageId,
    /// 抽屉当前/最后绘制的内容（关闭动画期间保留，避免切页瞬间重复绘制时钟页）
    pub drawer_page: PageId,
    /// 抽屉最后绘制的是否为设置页（同上，关闭动画期间保留）
    pub drawer_settings: bool,
    /// 上帧设置抽屉是否打开（关闭时提交代理输入，覆盖 ESC/页头 X/坞再点）
    settings_was_open: bool,
    pub clock: ClockPage,
    pub countdown: CountdownPage,
    pub world: WorldPage,
    pub weather: WeatherPage,
    pub alarm: AlarmPage,
}

impl Default for Pages {
    fn default() -> Self {
        Self::new()
    }
}

impl Pages {
    pub fn new() -> Pages {
        Pages {
            current: PageId::Clock,
            drawer_page: PageId::Clock,
            drawer_settings: false,
            settings_was_open: false,
            clock: ClockPage,
            countdown: CountdownPage::default(),
            world: WorldPage::default(),
            weather: WeatherPage,
            alarm: AlarmPage::default(),
        }
    }

    /// 总装配（PL017/PL032）：非时钟页/设置占右侧抽屉（PageHeader + 正文 + 可选 Footer；
    /// 滚动由各页 list_scroll 承担，无整页 ScrollArea），星盘主仪恒驻页面区。
    pub fn ui(&mut self, ui: &mut egui::Ui, state: &mut UiState, bus: &Bus) {
        self.current = state.current_page;
        // ESC：优先关世界搜索弹层，再关设置，否则回时钟（FIX018.15）
        let world_search_open = state.current_page == PageId::World
            && (!state.world_search_results.is_empty()
                || state.world_search_error.is_some()
                || state.world_searching);
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            if world_search_open {
                state.world_search_results.clear();
                state.world_search_error = None;
                state.world_searching = false;
            } else if state.settings_open {
                state.settings_open = false;
            } else if state.current_page != PageId::Clock {
                state.current_page = PageId::Clock;
            }
        }
        // PATCH001：设置打开沿从后端事实初始化代理草稿
        if !self.settings_was_open && state.settings_open {
            state.proxy_draft = ProxyDraft::from_prefs(&state.prefs);
        }
        // PATCH001：关闭沿只在草稿 dirty 时提交；ESC/页头 X/坞再点统一路径
        if proxy_commit_on_close(self.settings_was_open, state.settings_open)
            && state.proxy_draft.dirty
        {
            bus.send(FrontendCommand::SetWeatherProxy {
                enabled: state.proxy_draft.enabled,
                server: state.proxy_draft.server.clone(),
            });
        }
        self.settings_was_open = state.settings_open;
        let drawer_open = self.current != PageId::Clock || state.settings_open;
        // 关闭动画期间仍要画「最后打开的那个抽屉」，不能跟着 self.current 切回时钟
        if drawer_open {
            if state.settings_open {
                self.drawer_settings = true;
            } else {
                self.drawer_settings = false;
                self.drawer_page = self.current;
            }
        }

        // 抽屉固定宽 350；窗口小于抽屉全宽断点时全宽左扩，不再保留主仪缩让
        let page_h = ui.available_height().max(0.0);
        let page_w = ui.available_width();
        let compact = page_w < crate::theme::layout_f32("drawer_full_width_breakpoint");
        let drawer_target_w = if compact {
            page_w
        } else {
            crate::theme::drawer_width(page_w)
        };

        // 抽屉开合动效（PL021）：弹簧值 t 同时驱动抽屉宽度与舞台宽度——
        // 星盘/读数/倍率条随 stage_w 连续缩放；reduce_motion 直接落位
        let target = if drawer_open { 1.0 } else { 0.0 };
        let t = if crate::theme::reduce_motion(ui.ctx()) {
            state.drawer_spring.value = target;
            state.drawer_spring.velocity = 0.0;
            target
        } else {
            let (hz, zeta) = crate::theme::drawer_spring_params();
            let dt = ui.input(|i| i.stable_dt);
            if state.drawer_spring.step(target, dt, hz, zeta) {
                ui.ctx().request_repaint();
            }
            state.drawer_spring.value.clamp(0.0, 1.0)
        };
        let drawer_w = drawer_target_w * t;
        let stage_w = (page_w - drawer_w).max(0.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if stage_w > 1.0 {
                ui.allocate_ui_with_layout(
                    egui::vec2(stage_w, page_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |stage| {
                        egui::Frame::new()
                            // PL035 追加：舞台透明，露出下面的飞天背景
                            .fill(egui::Color32::TRANSPARENT)
                            .inner_margin(egui::Margin::same(0))
                            .show(stage, |inner| {
                                self.clock.ui(inner, state, bus);
                            });
                    },
                );
            }
            if drawer_w > 0.5 {
                // 抽屉整体背光：暖金、最大 8px、很淡；先画在抽屉背景之下
                let page_rect = ui.max_rect();
                let drawer_rect = egui::Rect::from_min_size(
                    egui::pos2(page_rect.right() - drawer_w, page_rect.top()),
                    egui::vec2(drawer_w, page_h),
                );
                // 光晕单独放 Foreground 层：不被页面区/抽屉自身裁剪，且在所有内容之上；
                // 内部 alpha 恒 0，所以盖在内容上不改变抽屉内部，只露出四边外扩的暖金
                let glow_painter = ui
                    .ctx()
                    .layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::unique("drawer_glow"),
                    ))
                    .with_clip_rect(ui.ctx().content_rect());
                crate::widgets::ring_glow::paint_rect_glow(
                    &glow_painter,
                    drawer_rect,
                    0.0,
                    crate::theme::accent_color(),
                    8.0,
                    0.3,
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(drawer_w, page_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |area| {
                        let rect = area.max_rect();
                        // 开合时整体淡入淡出（背景/边框/内容同一透明度）
                        area.set_opacity(t.clamp(0.0, 1.0));
                        area.painter().rect_filled(rect, 0, crate::theme::card_bg());
                        area.painter().rect_stroke(
                            rect,
                            egui::epaint::CornerRadius::same(0),
                            egui::Stroke::new(1.0, crate::theme::border_color()),
                            egui::StrokeKind::Inside,
                        );
                        let (title, subtitle) = if self.drawer_settings {
                            (tr(Keys::PageSettings), None)
                        } else {
                            (page_title(self.drawer_page), None)
                        };
                        if crate::widgets::page_header::show(area, title, subtitle) {
                            if self.drawer_settings {
                                state.settings_open = false;
                            } else {
                                state.current_page = PageId::Clock;
                            }
                        }
                        let content_pad_x = crate::theme::layout_f32("drawer_content_pad_x");
                        let content_pad_top = crate::theme::layout_f32("drawer_content_pad_top");
                        let content_min_w = crate::theme::layout_f32("drawer_content_min_w");
                        let content = egui::Frame::new().inner_margin(egui::Margin {
                            left: content_pad_x as i8,
                            right: content_pad_x as i8,
                            top: content_pad_top as i8,
                            bottom: 0,
                        });
                        // 抽屉开合动画早期宽度不足：内容不画，避免负宽度触发 egui panic
                        if drawer_w > 2.0 * content_pad_x + content_min_w {
                            content.show(area, |body| {
                                // 所有抽屉页正文共用：正文裁到内容区，并为右侧滚动条
                                // 让出「内容右边 → 抽屉右边」间隔中的绘制/命中空间
                                let bar_room = crate::theme::layout_f32("scroll_bar_gap")
                                    + crate::theme::layout_f32("scroll_bar_w")
                                    + crate::theme::layout_f32("scroll_thumb_hit_pad_x");
                                let clip = body.clip_rect().intersect(egui::Rect::from_min_max(
                                    body.max_rect().min,
                                    egui::pos2(
                                        body.max_rect().right() + bar_room,
                                        body.max_rect().bottom(),
                                    ),
                                ));
                                body.set_clip_rect(clip);
                                if self.drawer_settings {
                                    settings::ui(body, state, bus);
                                } else {
                                    let page: &mut dyn Page = match self.drawer_page {
                                        PageId::Clock => &mut self.clock,
                                        PageId::Countdown => &mut self.countdown,
                                        PageId::World => &mut self.world,
                                        PageId::Weather => &mut self.weather,
                                        PageId::Alarm => &mut self.alarm,
                                    };
                                    page.ui(body, state, bus);
                                }
                            });
                        }
                    },
                );
            }
        });
    }
}

/// 抽屉页标题（结构即信息；PL017 页头；PL038 按语言）
pub fn page_title(page: PageId) -> &'static str {
    match page {
        PageId::Clock => tr(Keys::PageClock),
        PageId::Countdown => tr(Keys::PageCountdown),
        PageId::World => tr(Keys::PageWorld),
        PageId::Weather => tr(Keys::PageWeather),
        PageId::Alarm => tr(Keys::PageAlarm),
    }
}

/// 快捷闹钟分钟选项（base.json quick_alarm_minutes token；A005 #9 零硬编码——
/// 缺键按 token 表损坏快速失败，不在代码侧复制数值）
/// FIX006.10：结果 OnceLock 缓存（消除每帧数组解析 + Vec 分配）
pub fn quick_alarm_minutes() -> &'static [i64] {
    static CACHE: std::sync::OnceLock<Vec<i64>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        accel_core::static_config::Static::get()
            .base
            .get("quick_alarm_minutes")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
            .unwrap_or_else(|| panic!("base.json 缺 quick_alarm_minutes token"))
    })
}

// ===== 五页实体 =====

/// 时钟页（impl 在 pages/clock.rs——星盘主仪）
#[derive(Default)]
pub struct ClockPage;

/// 倒计时页（impl 在 pages/countdown.rs——抽屉页）
#[derive(Default)]
pub struct CountdownPage {
    /// 近期节日选中项（会话级；跨日或点 hero 中国结恢复默认春节）
    pub selected_festival: Option<(chrono::NaiveDate, String)>,
    /// 目标时刻输入错误标记（点添加失败后显示，输入变化清除）
    pub time_error: bool,
    /// 列表滚动状态（PL028 公共组件）
    pub list_scroll: crate::widgets::list_scroll::ListScrollState,
}

/// 世界时钟页（impl 在 pages/world.rs——抽屉页）
#[derive(Default)]
pub struct WorldPage {
    /// 列表滚动状态（PL028 公共组件）
    pub list_scroll: crate::widgets::list_scroll::ListScrollState,
}

/// 天气页（impl 在 pages/weather.rs——抽屉页）
#[derive(Default)]
pub struct WeatherPage;

/// 闹钟页（impl 在 pages/alarm.rs——抽屉页）
#[derive(Default)]
pub struct AlarmPage {
    /// 列表滚动状态（公共组件）
    pub list_scroll: crate::widgets::list_scroll::ListScrollState,
}

/// 设置抽屉 true→false 时提交代理输入（纯函数可测）
pub fn proxy_commit_on_close(was_open: bool, open: bool) -> bool {
    was_open && !open
}

#[cfg(test)]
mod tests {
    use super::proxy_commit_on_close;

    #[test]
    fn proxy_commits_only_on_close() {
        // FIX013.24：关闭沿提交一次；保持打开/保持关闭都不提交
        assert!(proxy_commit_on_close(true, false));
        assert!(!proxy_commit_on_close(true, true));
        assert!(!proxy_commit_on_close(false, false));
        assert!(!proxy_commit_on_close(false, true));
    }
}

// ===== src/pages/mod.rs 说明区 =====
// 输入：UiState（current_page/settings_open 等）+ 各页自持临时输入态；输出：装配
// 逻辑步骤：ESC 关设置/回时钟 → 设置关闭沿提交代理 → current 镜像 →
//   非 Clock/设置右抽屉（PageHeader + 正文 + 可选 Footer；固定 350；<760 全宽）→
//   正文统一裁到抽屉内容区 → 页面区星盘主仪恒驻
// 设计理由（PL017/PL032/PL035 追加）：时钟是「住在里面」的仪表——主仪永不下场，
//   抽屉页是「查阅」用的临时面板；飞天背景由 window.rs 画在 full 客户区，
//   本层舞台 Frame 透明以露出背景；抽屉只改 stage_w/drawer_w，不影响背景
// 异常处理：无 panic 面（页 id 固定五档，match 穷尽）
// 关联依赖：crate::bus（Bus/PageId/UiState）/widgets::page_header；消费方：window.rs
