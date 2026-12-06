//! AccelWorld 核心业务库（accel-core）
//! 镜像 Python 侧 modules/config/data/utils 四层，零 GUI 依赖；
//! 前端写操作经 interface 命令/事件总线；只读访问允许直取（A005 #12）

pub mod alarm;
pub mod audio;
pub mod chinese_calendar;
pub mod countdown_input;
pub mod data;
pub mod day_cache;
pub mod i18n;
pub mod interface;
pub mod settings;
pub mod static_config;
pub mod time_dilation;
pub mod types;
pub mod util;
pub mod weather;
pub mod world_search;

pub use i18n::Keys;

// ===== src/lib.rs 说明区 =====
// 模块清单（镜像映射表对位）：
//   types.rs           ← interface/types.py（跨层 DTO 转出）
//   interface.rs       ← interface/app_interface.py（七域契约 + 命令/事件总线）
//   i18n.rs            ← 词条表（PL038；build.rs 生成 Keys，扁平 JSON 编译期嵌入）
//   time_dilation.rs   ← modules/time_dilation.py（PL011.10）
//   chinese_calendar.rs ← modules/chinese_calendar.py（PL012 落地）
//   weather.rs         ← modules/weather_service.py（PL011.11/.12）
//   alarm.rs           ← modules/alarm_service.py（PL012 落地）
//   settings.rs        ← config/settings.py（PL011.09）
//   static_config.rs   ← config/static/static_config.py（PL011.05）
//   data/              ← weather_codes/continents 静态表 + timezones（仅测试）；
//                        world_cities.rs 仅拼音工具，城市主表在 SQLite
//   audio.rs           ← 铃声播放（core，平台失败降级）
//   countdown_input.rs ← 倒计时输入解析
//   day_cache.rs       ← 农历日缓存（本地日期 + pid tmp）
//   util/              ← utils/（retry/file_io/paths；logger 由 app 侧 tracing 承接）
//   world_search.rs    ← 世界城市搜索 + SQLite 城市主表/缓存（PL028；291 城）
// 依赖方向：app → core；interface → 业务模块 → data/util；core 不依赖 app。
// 业务模块间只读依赖（time_dilation→chinese_calendar、settings→world_search）需注释说明
// utils/logger 的 Rust 对等物为 tracing（app 侧初始化），core 只发日志不配日志
