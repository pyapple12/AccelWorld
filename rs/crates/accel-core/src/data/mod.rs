//! 静态数据表总装（城市主表在 SQLite，本模块保留数据表/拼音工具）
//! PL011.06 落地；PL029 起生产含 weather_codes/continents，timezones 仅测试/数据表校验

pub mod continents;
#[cfg(test)]
pub mod timezones;
pub mod weather_codes;
pub mod world_cities;

// ===== src/data/mod.rs 说明区 =====
// 数据来源：rs/data/weather_codes.json（生产）、rs/config/static/continents.json（生产）、
//   rs/data/timezones.json（仅测试/数据表校验）、rs/assets/world_cache.sqlite（城市主表预置库）；
//   world_cities.rs 仅保留拼音工具
// 删除记录：2026-11-22 PL029 删除 cities.json 17 城天气表
// 加载方式：include_str! 编译期嵌入（只读静态表，无须运行时文件 IO）
// 对位：timezones.rs ← data/timezones.py；weather_codes.rs ← data/weather_codes.py；
//   continents.rs ← config/static/continents.json；world_cities.rs ← 仅拼音工具
//   （城市主表已迁 SQLite，PL028 扩表；PL029 天气城市改由世界页 hero 决定）
