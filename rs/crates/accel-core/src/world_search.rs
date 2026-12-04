//! 世界时钟城市搜索（PL028）：291 城 SQLite 主表（预置 db）+ Open-Meteo geocoding 缓存。
//! SQLite 落盘（exe 同目录 world_cache.sqlite）；中文/英文/拼音/首字母匹配。

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::OnceLock;

use chrono::{DateTime, Datelike, NaiveDate, Offset, Timelike, Utc};
use chrono_tz::Tz;
use rusqlite::{Connection, params};
use serde_json::Value;

use crate::data::world_cities;

/// 城市条目（内置 291 城 / geocoding 结果 / 用户自定义城市共用）
#[derive(Debug, Clone, PartialEq)]
pub struct WorldCityEntry {
    pub name: String,
    pub name_en: String,
    pub pinyin: String,
    pub initials: String,
    pub country: String,
    pub country_code: String,
    pub admin1: String,
    pub tz: String,
    pub lat: f64,
    pub lon: f64,
    /// GeoNames 地点类型（PPLC/PPLA/PPL/AIRP…；搜索过滤用）
    pub feature_code: String,
    /// 人口（搜索过滤 + 弹层显示）
    pub population: i64,
}

/// 预置城市库（291 城 city 表；首次启动写到 exe 同目录）
const SEED_DB: &[u8] = include_bytes!("../../../assets/world_cache.sqlite");
/// 预置 city 行数（旧库检测）
const CITY_SEED_COUNT: i64 = 291;

/// 城市主表内存快照（来源 SQLite `city` 表；启动时加载）
static CITIES: OnceLock<Vec<WorldCityEntry>> = OnceLock::new();

/// 全局城市快照（未初始化时为空；仅由 load_cities_or_seed 非空 set）
fn global_cities() -> &'static [WorldCityEntry] {
    CITIES.get().map(Vec::as_slice).unwrap_or(&[])
}

/// 旧 50 城优先序（IANA → 城市名迁移时优先选这些，避免扩表后首匹配漂移）
const PREFERRED: &[&str] = &[
    "北京",
    "上海",
    "广州",
    "深圳",
    "杭州",
    "成都",
    "武汉",
    "西安",
    "重庆",
    "南京",
    "香港",
    "台北",
    "东京",
    "大阪",
    "首尔",
    "新加坡",
    "曼谷",
    "吉隆坡",
    "雅加达",
    "马尼拉",
    "孟买",
    "新德里",
    "迪拜",
    "利雅得",
    "伦敦",
    "巴黎",
    "柏林",
    "罗马",
    "马德里",
    "阿姆斯特丹",
    "苏黎世",
    "莫斯科",
    "伊斯坦布尔",
    "雅典",
    "纽约",
    "洛杉矶",
    "旧金山",
    "芝加哥",
    "多伦多",
    "温哥华",
    "墨西哥城",
    "圣保罗",
    "布宜诺斯艾利斯",
    "悉尼",
    "墨尔本",
    "珀斯",
    "奥克兰",
    "开罗",
    "约翰内斯堡",
    "内罗毕",
];

/// IANA 时区串 → 城市名（旧存档迁移；旧 50 城优先，再全表首匹配）
pub fn name_of_tz(tz: &str) -> Option<&'static str> {
    for name in PREFERRED {
        if let Some(c) = global_cities()
            .iter()
            .find(|c| c.name == *name && c.tz == tz)
        {
            return Some(c.name.as_str());
        }
    }
    global_cities()
        .iter()
        .find(|c| c.tz == tz)
        .map(|c| c.name.as_str())
}

/// 全部城市名（仅 core 测试锚定；生产无消费）
#[cfg(test)]
pub fn all_names() -> Vec<&'static str> {
    global_cities().iter().map(|c| c.name.as_str()).collect()
}

/// 名称 → 城市（SQLite 快照）
pub fn by_name(name: &str) -> Option<&'static WorldCityEntry> {
    global_cities().iter().find(|c| c.name == name)
}

/// 名称 → IANA 时区（跨 crate 测试锚定，app pages/world 测试使用；生产走 SQLite 快照）
pub fn tz_of(name: &str) -> Option<&'static str> {
    by_name(name).map(|c| c.tz.as_str())
}

/// 搜索缓存（SQLite；城市主表 + geocode 结果 + 自定义城市）
pub struct WorldSearch {
    path: PathBuf,
    cities: Vec<WorldCityEntry>,
}

impl Default for WorldSearch {
    /// 默认构造（生产 exe 同目录 world_cache.sqlite）
    fn default() -> Self {
        Self::new()
    }
}

impl WorldSearch {
    /// 生产路径：exe 同目录 world_cache.sqlite（与 weather_cache/ 同级）
    pub fn new() -> Self {
        let search = Self::with_path(crate::util::paths::exe_dir().join("world_cache.sqlite"));
        search.migrate_custom_cities();
        search
    }

    /// 测试/指定路径：确保预置库存在，加载 city 表快照
    pub fn with_path(path: PathBuf) -> Self {
        let mut search = Self {
            path,
            cities: Vec::new(),
        };
        search.cities = search.load_cities_or_seed();
        // 空快照不写入全局缓存——否则一次失败会让 CITIES 永久为空
        if !search.cities.is_empty() {
            let _ = CITIES.set(search.cities.clone());
        }
        search
    }

    /// 初始化并读取城市表；任何失败都记 error（不再静默空列表）
    /// FIX016.04：行级/列级损坏时按 seed 重建 city 表（保留 custom/geo），再读一次
    fn load_cities_or_seed(&self) -> Vec<WorldCityEntry> {
        if let Err(e) = self.ensure_seed_db() {
            tracing::error!("世界城市库初始化失败: {}（{e}）", self.path.display());
        }
        match self.load_cities() {
            Ok(list) if !list.is_empty() => list,
            Ok(_) => {
                tracing::error!("世界城市库为空: {}", self.path.display());
                Vec::new()
            }
            Err(e) => {
                tracing::error!("世界城市库读取失败: {}（{e}）", self.path.display());
                self.backup_before_rebuild();
                match self.rebuild_city_table() {
                    Ok(()) => match self.load_cities() {
                        Ok(list) if !list.is_empty() => {
                            tracing::warn!(
                                "世界城市库已按预置 seed 重建 city 表: {}",
                                self.path.display()
                            );
                            list
                        }
                        Ok(_) => {
                            tracing::error!("世界城市库重建后仍为空: {}", self.path.display());
                            Vec::new()
                        }
                        Err(e) => {
                            tracing::error!(
                                "世界城市库重建后读取失败: {}（{e}）",
                                self.path.display()
                            );
                            Vec::new()
                        }
                    },
                    Err(e) => {
                        tracing::error!(
                            "世界城市库按 seed 重建失败: {}（{e}）",
                            self.path.display()
                        );
                        Vec::new()
                    }
                }
            }
        }
    }

    /// 预置库：文件不存在则写出嵌入 db；旧库 city 行数不符则事务重建 city 表；
    /// 仅 DatabaseCorrupt/NotADatabase 用「临时文件 + rename」整体重建（自定义城市会丢失）；
    /// 锁/权限等瞬时错误保留原库，交给下次启动
    fn ensure_seed_db(&self) -> rusqlite::Result<()> {
        if !self.path.exists() {
            self.write_seed_file(&self.path)?;
            return Ok(());
        }
        match self.sync_seed_table() {
            Ok(()) => Ok(()),
            Err(e) if is_corrupt_db(&e) => {
                tracing::warn!(
                    "世界城市库损坏，按预置库重建（自定义城市将丢失）: {}（{e}）",
                    self.path.display()
                );
                self.backup_before_rebuild();
                self.rebuild_from_seed()
            }
            Err(e) => {
                // 锁/AV/权限等瞬时错误不再当损坏：保留原库，交给下次启动
                tracing::error!(
                    "世界城市库暂不可用，保留原库不重建: {}（{e}）",
                    self.path.display()
                );
                Err(e)
            }
        }
    }

    /// 重建前备份旧库（FIX014.7）：自定义城市至少可人工恢复
    fn backup_before_rebuild(&self) {
        if !self.path.exists() {
            return;
        }
        let bak = self.path.with_extension("sqlite.bak");
        match std::fs::copy(&self.path, &bak) {
            Ok(_) => tracing::warn!("世界城市库重建前已备份: {}", bak.display()),
            Err(e) => tracing::warn!("世界城市库重建前备份失败: {}（{e}）", bak.display()),
        }
    }

    /// 写预置库字节（父目录不存在时补建）
    fn write_seed_file(&self, path: &std::path::Path) -> rusqlite::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        }
        std::fs::write(path, SEED_DB)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
    }

    /// 行数不符时从嵌入 seed 重建 city 表：ATTACH 必须在事务外，DELETE/INSERT 包事务
    fn sync_seed_table(&self) -> rusqlite::Result<()> {
        self.sync_seed_table_impl(false)
    }

    /// 强制按 seed 重建 city 表（FIX016.04：行级解码失败自愈；保留 custom/geo 表）
    fn rebuild_city_table(&self) -> rusqlite::Result<()> {
        self.sync_seed_table_impl(true)
    }

    /// 种子表同步：force=false 仅行数不符时补；force=true 强制整表复制。
    /// ATTACH 必须在事务外，失败清理 tmp；列清单与 seed 表严格对应。
    fn sync_seed_table_impl(&self, force: bool) -> rusqlite::Result<()> {
        let mut conn = self.open()?;
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM city", [], |r| r.get(0))?;
        if !force && count == CITY_SEED_COUNT {
            return Ok(());
        }
        let tmp = self.path.with_extension("seed.tmp");
        self.write_seed_file(&tmp)?;
        if let Err(e) = conn.execute(
            "ATTACH DATABASE ?1 AS seed",
            params![tmp.to_string_lossy().to_string()],
        ) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        let result = (|| -> rusqlite::Result<()> {
            let tx = conn.transaction()?;
            tx.execute("DELETE FROM city", [])?;
            tx.execute("INSERT INTO city SELECT * FROM seed.city", [])?;
            tx.commit()
        })();
        let detach = conn.execute("DETACH DATABASE seed", []);
        let _ = std::fs::remove_file(&tmp);
        result?;
        detach?;
        Ok(())
    }

    /// 整体重建：先写同目录临时文件，再删除旧文件并 rename（Windows rename 不覆盖）
    fn rebuild_from_seed(&self) -> rusqlite::Result<()> {
        let tmp = self.path.with_extension("rebuild.tmp");
        self.write_seed_file(&tmp)?;
        if self.path.exists() {
            std::fs::remove_file(&self.path)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        }
        std::fs::rename(&tmp, &self.path)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
    }

    /// 从 SQLite 读 city 表全量快照（按 sort_order 排序）
    fn load_cities(&self) -> rusqlite::Result<Vec<WorldCityEntry>> {
        let conn = self.open()?;
        let mut stmt = conn.prepare(
            "SELECT name,name_en,pinyin,initials,country,country_code,admin1,population,tz,lat,lon \
             FROM city ORDER BY sort_order",
        )?;
        let rows = stmt.query_map([], row_to_city)?;
        rows.collect()
    }

    /// 旧自定义城市补全：本地表同名覆盖；国内城市补国家代码与拼音英文名
    pub fn migrate_custom_cities(&self) {
        for mut e in self.custom_cities().unwrap_or_default() {
            if builtin_entry(&e.name).is_some() {
                // FIX015.11：内置优先——删除同名 custom，避免内置 + custom 双份
                let _ = self.remove_custom(&e.name);
                continue;
            }
            let mut changed = false;
            if e.country_code.is_empty() && e.country == "中国" {
                e.country_code = "CN".to_string();
                changed = true;
            }
            if matches!(e.country_code.as_str(), "CN" | "HK" | "TW" | "MO") {
                let (pinyin, _) = world_cities::pinyin_of(&e.name);
                // FIX018.23：ASCII 自定义名无拼音时保留原 name_en，不清空
                if !pinyin.is_empty() && e.name_en != pinyin {
                    e.name_en = pinyin;
                    changed = true;
                }
            }
            if changed {
                let _ = self.add_custom(&e);
            }
        }
    }

    /// 内置 291 城 + 自定义城市的本地匹配（中文/英文/拼音/首字母）
    pub fn local_matches(&self, query: &str) -> Vec<WorldCityEntry> {
        let q = normalize_query(query);
        if q.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<WorldCityEntry> = self
            .cities
            .iter()
            .filter(|e| matches_entry(e, &q))
            .cloned()
            .collect();
        out.extend(
            self.custom_cities()
                .unwrap_or_default()
                .into_iter()
                .filter(|e| matches_entry(e, &q)),
        );
        out.sort_by_key(|a| search_rank(a, &q));
        // FIX015.11：同名不同 rank 可能不相邻，按 name 全局去重保序
        let mut seen = HashSet::new();
        out.retain(|e| seen.insert(e.name.clone()));
        out
    }

    /// 名称 → 内置或自定义条目
    pub fn entry_by_name(&self, name: &str) -> Option<WorldCityEntry> {
        if let Some(e) = self.cities.iter().find(|e| e.name == name) {
            return Some(e.clone());
        }
        self.custom_by_name(name)
    }

    /// 缓存命中（TTL 内）：返回该 query 的 geocoding 结果
    pub fn cached(&self, query: &str) -> Option<Vec<WorldCityEntry>> {
        self.cached_rows(query, false)
    }

    /// 缓存命中（忽略 TTL）：供网络失败时离线回退旧候选（FIX015.09）
    pub fn cached_any_age(&self, query: &str) -> Option<Vec<WorldCityEntry>> {
        self.cached_rows(query, true)
    }

    /// 缓存读取单源：ignore_ttl=false 时按 FIX014.20 TTL 过期即未命中；
    /// 读取失败逐级日志（FIX015.02：不再 `.ok()?` 静默）
    fn cached_rows(&self, query: &str, ignore_ttl: bool) -> Option<Vec<WorldCityEntry>> {
        let q = normalize_query(query);
        if q.is_empty() {
            return None;
        }
        let conn = match self.open() {
            Ok(conn) => conn,
            Err(e) => {
                tracing::warn!("世界城市缓存读取失败（打开）: {e}");
                return None;
            }
        };
        let fetched: i64 = match conn.query_row(
            "SELECT fetched_at FROM geo_cache WHERE query = ?1 LIMIT 1",
            params![q],
            |row| row.get(0),
        ) {
            Ok(v) => v,
            // 正常 cache miss：与 custom_by_name:580 同口径，不打 WARN
            Err(rusqlite::Error::QueryReturnedNoRows) => return None,
            Err(e) => {
                tracing::warn!("世界城市缓存读取失败（TTL 查询）: {e}");
                return None;
            }
        };
        // FIX014.20：geocode 缓存 TTL，过期按未命中重新拉取
        let age = epoch_secs().saturating_sub(fetched).max(0) as u64;
        if !ignore_ttl && age > geocode_ttl_secs() {
            return None;
        }
        let mut stmt = match conn.prepare(
            "SELECT name,name_en,pinyin,initials,country,country_code,admin1,tz,lat,lon,feature_code,population \
             FROM geo_result WHERE query=?1 ORDER BY rank",
        ) {
            Ok(stmt) => stmt,
            Err(e) => {
                tracing::warn!("世界城市缓存读取失败（prepare）: {e}");
                return None;
            }
        };
        let rows = match stmt.query_map(params![q], row_to_entry) {
            Ok(rows) => rows,
            Err(e) => {
                tracing::warn!("世界城市缓存读取失败（查询）: {e}");
                return None;
            }
        };
        let rows = match rows.collect::<Result<Vec<_>, _>>() {
            Ok(rows) => rows,
            Err(e) => {
                tracing::warn!("世界城市缓存读取失败（行解码）: {e}");
                return None;
            }
        };
        if rows.is_empty() { None } else { Some(rows) }
    }

    /// 写入 geocoding 结果（事务；失败仅日志）
    pub fn store_candidates(&self, query: &str, results: &[WorldCityEntry]) {
        let q = normalize_query(query);
        // FIX015.12：落库前复用同一合法性过滤，防测试/未来调用方绕过解析层
        let results: Vec<WorldCityEntry> = results
            .iter()
            .filter(|e| valid_geocode_entry(e))
            .cloned()
            .collect();
        if q.is_empty() || results.is_empty() {
            return;
        }
        let mut conn = match self.open() {
            Ok(conn) => conn,
            Err(e) => {
                tracing::warn!("世界城市缓存写入失败（打开城市库）: {e}");
                return;
            }
        };
        let tx = match conn.transaction() {
            Ok(tx) => tx,
            Err(e) => {
                tracing::warn!("世界城市缓存事务开启失败: {e}");
                return;
            }
        };
        let now = epoch_secs();
        // FIX014.20：顺手清理过期 query，避免 geo_result 无界增长（清理失败不阻断主写）
        let cutoff = now.saturating_sub(geocode_ttl_secs() as i64);
        let _ = tx.execute(
            "DELETE FROM geo_result WHERE query IN (SELECT query FROM geo_cache WHERE fetched_at < ?1)",
            params![cutoff],
        );
        let _ = tx.execute(
            "DELETE FROM geo_cache WHERE fetched_at < ?1",
            params![cutoff],
        );
        // FIX015.02：主写路径逐条收集首错，不再 `let _ =` 全吞
        let mut write_err = None;
        if let Err(e) = tx.execute("DELETE FROM geo_result WHERE query=?1", params![q]) {
            write_err = Some(e);
        }
        if write_err.is_none()
            && let Err(e) = tx.execute(
                "INSERT OR REPLACE INTO geo_cache(query,fetched_at) VALUES(?1,?2)",
                params![q, now],
            )
        {
            write_err = Some(e);
        }
        if write_err.is_none() {
            for (rank, e) in results.iter().enumerate() {
                if let Err(err) = tx.execute(
                    "INSERT OR REPLACE INTO geo_result(
                        query,rank,name,name_en,pinyin,initials,country,country_code,admin1,tz,lat,lon,feature_code,population
                     ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                    params![
                        q,
                        rank as i64,
                        e.name,
                        e.name_en,
                        e.pinyin,
                        e.initials,
                        e.country,
                        e.country_code,
                        e.admin1,
                        e.tz,
                        e.lat,
                        e.lon,
                        e.feature_code,
                        e.population
                    ],
                ) {
                    write_err = Some(err);
                    break;
                }
            }
        }
        if let Some(e) = write_err {
            tracing::warn!("世界城市缓存写入失败: {e}");
            return;
        }
        if let Err(e) = tx.commit() {
            tracing::warn!("世界城市缓存写入失败: {e}");
        }
    }

    /// 用户自定义城市（geocoding 选中后落盘）；读取失败返 None（FIX014.7：
    /// 与“确实没有自定义城市”的 Some(空) 区分，避免 bus 用空集合覆盖旧快照）
    pub fn custom_cities(&self) -> Option<Vec<WorldCityEntry>> {
        let conn = match self.open() {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("自定义城市读取失败（打开城市库）: {e}");
                return None;
            }
        };
        let mut stmt = match conn.prepare(
            "SELECT name,name_en,pinyin,initials,country,country_code,admin1,tz,lat,lon,feature_code,population \
             FROM custom_city ORDER BY created_at",
        ) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("自定义城市读取失败（prepare）: {e}");
                return None;
            }
        };
        match stmt.query_map([], row_to_entry) {
            // FIX015.02：行级解码失败不得静默丢行后返回 Some(空)——bus 会用空集合覆盖旧快照
            Ok(rows) => match rows.collect::<Result<Vec<_>, _>>() {
                Ok(rows) => Some(rows),
                Err(e) => {
                    tracing::warn!("自定义城市读取失败（行解码）: {e}");
                    None
                }
            },
            Err(e) => {
                tracing::warn!("自定义城市读取失败（query）: {e}");
                None
            }
        }
    }

    /// 自定义城市按名查（失败日志；无此城市返回 None）
    pub fn custom_by_name(&self, name: &str) -> Option<WorldCityEntry> {
        let conn = match self.open() {
            Ok(conn) => conn,
            Err(e) => {
                tracing::warn!("自定义城市查询失败（打开）: {e}");
                return None;
            }
        };
        match conn.query_row(
            "SELECT name,name_en,pinyin,initials,country,country_code,admin1,tz,lat,lon,feature_code,population \
             FROM custom_city WHERE name=?1",
            params![name],
            row_to_entry,
        ) {
            Ok(entry) => Some(entry),
            Err(rusqlite::Error::QueryReturnedNoRows) => None,
            Err(e) => {
                tracing::warn!("自定义城市查询失败: {e}");
                None
            }
        }
    }

    /// 新增/覆盖自定义城市（打开/写入失败日志）
    pub fn add_custom(&self, entry: &WorldCityEntry) -> bool {
        let conn = match self.open() {
            Ok(conn) => conn,
            Err(e) => {
                tracing::warn!("自定义城市写入失败（打开）: {e}");
                return false;
            }
        };
        match conn.execute(
            "INSERT OR REPLACE INTO custom_city(
                name,name_en,pinyin,initials,country,country_code,admin1,tz,lat,lon,feature_code,population,created_at
             ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![
                entry.name,
                entry.name_en,
                entry.pinyin,
                entry.initials,
                entry.country,
                entry.country_code,
                entry.admin1,
                entry.tz,
                entry.lat,
                entry.lon,
                entry.feature_code,
                entry.population,
                epoch_secs()
            ],
        ) {
            Ok(_) => true,
            Err(e) => {
                tracing::warn!("自定义城市写入失败: {e}");
                false
            }
        }
    }

    /// 删除自定义城市（打开/删除失败记日志并返 false）
    pub fn remove_custom(&self, name: &str) -> bool {
        let conn = match self.open() {
            Ok(conn) => conn,
            Err(e) => {
                tracing::warn!("自定义城市删除失败（打开）: {e}");
                return false;
            }
        };
        match conn.execute("DELETE FROM custom_city WHERE name=?1", params![name]) {
            Ok(_) => true,
            Err(e) => {
                tracing::warn!("自定义城市删除失败: {e}");
                false
            }
        }
    }

    /// 打开城市库：1s busy_timeout + user_version 迁移（补表/补列）
    fn open(&self) -> rusqlite::Result<Connection> {
        let conn = Connection::open(&self.path)?;
        // FIX014.7：多实例/AV 瞬时锁不立刻失败；1s 内重试
        conn.busy_timeout(std::time::Duration::from_millis(1000))?;
        // schema 迁移只跑一次：旧库 user_version=0 时补表/补列后写 1
        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version >= 1 {
            return Ok(conn);
        }
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS city(
                name TEXT PRIMARY KEY,
                name_en TEXT NOT NULL DEFAULT '',
                pinyin TEXT NOT NULL DEFAULT '',
                initials TEXT NOT NULL DEFAULT '',
                country TEXT NOT NULL DEFAULT '',
                country_code TEXT NOT NULL DEFAULT '',
                admin1 TEXT NOT NULL DEFAULT '',
                population INTEGER NOT NULL DEFAULT 0,
                tz TEXT NOT NULL,
                lat REAL NOT NULL,
                lon REAL NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS geo_cache(
                query TEXT PRIMARY KEY,
                fetched_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS geo_result(
                query TEXT NOT NULL,
                rank INTEGER NOT NULL,
                name TEXT NOT NULL,
                name_en TEXT NOT NULL DEFAULT '',
                pinyin TEXT NOT NULL DEFAULT '',
                initials TEXT NOT NULL DEFAULT '',
                country TEXT NOT NULL DEFAULT '', country_code TEXT NOT NULL DEFAULT '', feature_code TEXT NOT NULL DEFAULT '', population INTEGER NOT NULL DEFAULT 0,
                admin1 TEXT NOT NULL DEFAULT '',
                tz TEXT NOT NULL,
                lat REAL NOT NULL,
                lon REAL NOT NULL,
                PRIMARY KEY(query, rank)
             );
             CREATE TABLE IF NOT EXISTS custom_city(
                name TEXT PRIMARY KEY,
                name_en TEXT NOT NULL DEFAULT '',
                pinyin TEXT NOT NULL DEFAULT '',
                initials TEXT NOT NULL DEFAULT '',
                country TEXT NOT NULL DEFAULT '', country_code TEXT NOT NULL DEFAULT '', feature_code TEXT NOT NULL DEFAULT '', population INTEGER NOT NULL DEFAULT 0,
                admin1 TEXT NOT NULL DEFAULT '',
                tz TEXT NOT NULL,
                lat REAL NOT NULL,
                lon REAL NOT NULL,
                created_at INTEGER NOT NULL
             );",
        )?;
        // 旧库补列：按 pragma_table_info 判断，缺列才 ALTER（FIX016.04：不再吞掉非重复列错误）
        add_column_if_missing(
            &conn,
            "geo_result",
            "country_code",
            "ALTER TABLE geo_result ADD COLUMN country_code TEXT NOT NULL DEFAULT ''",
        )?;
        add_column_if_missing(
            &conn,
            "custom_city",
            "country_code",
            "ALTER TABLE custom_city ADD COLUMN country_code TEXT NOT NULL DEFAULT ''",
        )?;
        add_column_if_missing(
            &conn,
            "geo_result",
            "feature_code",
            "ALTER TABLE geo_result ADD COLUMN feature_code TEXT NOT NULL DEFAULT ''",
        )?;
        add_column_if_missing(
            &conn,
            "custom_city",
            "feature_code",
            "ALTER TABLE custom_city ADD COLUMN feature_code TEXT NOT NULL DEFAULT ''",
        )?;
        add_column_if_missing(
            &conn,
            "geo_result",
            "population",
            "ALTER TABLE geo_result ADD COLUMN population INTEGER NOT NULL DEFAULT 0",
        )?;
        add_column_if_missing(
            &conn,
            "custom_city",
            "population",
            "ALTER TABLE custom_city ADD COLUMN population INTEGER NOT NULL DEFAULT 0",
        )?;
        conn.pragma_update(None, "user_version", 1)?;
        Ok(conn)
    }
}

/// 旧库补列：仅当 pragma_table_info 显示缺列时 ALTER；非重复列错误向上抛
fn add_column_if_missing(
    conn: &rusqlite::Connection,
    table: &str,
    column: &str,
    ddl: &str,
) -> rusqlite::Result<()> {
    let exists: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name=?1"),
        params![column],
        |row| row.get(0),
    )?;
    if exists == 0 {
        conn.execute(ddl, [])?;
    }
    Ok(())
}

/// 内置城市按名查（世界页 hero/list 渲染用；生产来自 SQLite 快照）
pub fn builtin_entry(name: &str) -> Option<WorldCityEntry> {
    global_cities().iter().find(|e| e.name == name).cloned()
}

/// IANA 时区是否可解析（自定义城市落库前校验）
pub fn valid_timezone(tz: &str) -> bool {
    tz.parse::<chrono_tz::Tz>().is_ok()
}

/// 城市当地日期相对本机本地日期（世界页第二行标签）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayRel {
    Yesterday,
    Today,
    Tomorrow,
}

/// 周几中文映射（周一..周日）
const WEEKDAY_CN: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

/// 城市当地时间快照（PATCH001：世界时钟换算单源）
#[derive(Debug, Clone, PartialEq)]
pub struct CityTime {
    /// "HH:MM:SS"
    pub hms: String,
    /// 当地日期 "YYYY-MM-DD"
    pub date: String,
    /// 周几中文（"周一"…"周日"）
    pub weekday: &'static str,
    /// "+8" / "-7" / "+5:30"
    pub offset: String,
    /// 相对本机本地日期
    pub day_rel: DayRel,
    /// 当地 6–18 时视为昼
    pub is_day: bool,
}

/// IANA 时区 + UTC 时刻 → 当地时间/偏移/相对日期/昼夜；非法时区返 None
/// `local_date` 由调用方传入本机本地日期，保证跨时区比较可测
pub fn city_time(tz: &str, utc: DateTime<Utc>, local_date: NaiveDate) -> Option<CityTime> {
    let tz: Tz = tz.parse().ok()?;
    let local = utc.with_timezone(&tz);
    let seconds = local.offset().fix().local_minus_utc();
    let sign = if seconds < 0 { "-" } else { "+" };
    let abs = seconds.abs();
    let hours = abs / 3600;
    let minutes = (abs % 3600) / 60;
    let offset = if minutes == 0 {
        format!("{sign}{hours}")
    } else {
        format!("{sign}{hours}:{minutes:02}")
    };
    let day_rel = match (local.date_naive() - local_date).num_days() {
        -1 => DayRel::Yesterday,
        0 => DayRel::Today,
        1 => DayRel::Tomorrow,
        _ => DayRel::Today,
    };
    Some(CityTime {
        hms: format!(
            "{:02}:{:02}:{:02}",
            local.hour(),
            local.minute(),
            local.second()
        ),
        date: local.format("%Y-%m-%d").to_string(),
        weekday: WEEKDAY_CN[local.weekday().num_days_from_monday() as usize],
        offset,
        day_rel,
        is_day: (6..18).contains(&local.hour()),
    })
}

/// Open-Meteo geocoding URL（调用方用天气/代理通道取 JSON；language 决定返回名称语言）
pub fn geocode_url(query: &str, language: &str) -> String {
    let mut url = reqwest::Url::parse("https://geocoding-api.open-meteo.com/v1/search")
        .expect("geocoding base URL 合法");
    let count = crate::static_config::Static::get()
        .base_i64("world_geocode_count")
        .max(1);
    url.query_pairs_mut()
        .append_pair("name", query)
        .append_pair("count", &count.to_string())
        .append_pair("language", language)
        .append_pair("format", "json");
    url.to_string()
}

/// geocode 条目合法性：名称非空、IANA 可解析、经纬度有限且在定义域
fn valid_geocode_entry(e: &WorldCityEntry) -> bool {
    !e.name.trim().is_empty()
        && valid_timezone(&e.tz)
        && e.lat.is_finite()
        && e.lon.is_finite()
        && (-90.0..=90.0).contains(&e.lat)
        && (-180.0..=180.0).contains(&e.lon)
}

/// 解析 geocoding 响应；名称/时区/经纬度非法条目跳过
pub fn parse_geocode(value: &Value) -> Vec<WorldCityEntry> {
    let mut out = Vec::new();
    let Some(results) = value.get("results").and_then(Value::as_array) else {
        return out;
    };
    for item in results {
        let Some(name) = item.get("name").and_then(Value::as_str) else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let Some(tz) = item.get("timezone").and_then(Value::as_str) else {
            continue;
        };
        let Some(lat) = item.get("latitude").and_then(Value::as_f64) else {
            continue;
        };
        let Some(lon) = item.get("longitude").and_then(Value::as_f64) else {
            continue;
        };
        // FIX015.12：非法 tz / 非有限或越界坐标不得进入候选与缓存
        if !valid_timezone(tz)
            || !lat.is_finite()
            || !lon.is_finite()
            || !(-90.0..=90.0).contains(&lat)
            || !(-180.0..=180.0).contains(&lon)
        {
            continue;
        }
        let (pinyin, initials) = world_cities::pinyin_of(name);
        let country_code = item
            .get("country_code")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        // 国内城市英文名直接用拼音；国外表外城市不靠 Open-Meteo 补英文
        let name_en = if matches!(country_code.as_str(), "CN" | "HK" | "TW" | "MO") {
            pinyin.clone()
        } else if name.is_ascii() {
            name.to_string()
        } else {
            String::new()
        };
        out.push(WorldCityEntry {
            name: name.to_string(),
            name_en,
            pinyin,
            initials,
            country: item
                .get("country")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            country_code,
            admin1: item
                .get("admin1")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            tz: tz.to_string(),
            lat,
            lon,
            feature_code: item
                .get("feature_code")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            population: item.get("population").and_then(Value::as_i64).unwrap_or(0),
        });
    }
    out
}

/// 是否“库损坏”类错误（FIX014.7）：只有这两类才允许整库重建
fn is_corrupt_db(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(e, _)
            if matches!(
                e.code,
                rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase
            )
    )
}

/// 城市筛选：仅居民点；排除区/小地方/农场/废弃/县级乡级驻地；人口需达阈值
pub fn passes_city_filter(e: &WorldCityEntry, min_population: i64) -> bool {
    if !e.feature_code.starts_with("PPL") {
        return false;
    }
    if matches!(
        e.feature_code.as_str(),
        "PPLX" | "PPLL" | "PPLS" | "PPLF" | "PPLH" | "PPLQ" | "PPLW" | "PPLR" | "PPLA3" | "PPLA4"
    ) {
        return false;
    }
    e.population >= min_population
}

/// 搜索词最大字符数（base.json `world_search_max_query_chars` 单源；防御上限）
pub fn max_query_chars() -> usize {
    crate::static_config::Static::get()
        .base_i64("world_search_max_query_chars")
        .max(1) as usize
}

/// 搜索串归一：截断、小写、去空白/撇号/连字符/点（拼音/英文/中文共用）
pub fn normalize_query(query: &str) -> String {
    query
        .trim()
        .chars()
        .take(max_query_chars())
        .collect::<String>()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '\'' | '-' | '.' | '’'))
        .collect()
}

/// 单条目是否命中归一化 query（中文/英文/拼音/首字母）
fn matches_entry(e: &WorldCityEntry, q: &str) -> bool {
    normalize_query(&e.name).contains(q)
        || normalize_query(&e.name_en).contains(q)
        || normalize_query(&e.pinyin).contains(q)
        || normalize_query(&e.initials).starts_with(q)
}

/// 排序：名称/英文/拼音前缀优先，再按包含
fn search_rank(e: &WorldCityEntry, q: &str) -> u8 {
    let n = normalize_query(&e.name);
    let en = normalize_query(&e.name_en);
    let py = normalize_query(&e.pinyin);
    if n.starts_with(q) || en.starts_with(q) || py.starts_with(q) {
        0
    } else if n.contains(q) || en.contains(q) || py.contains(q) {
        1
    } else {
        2
    }
}

/// city 表行 → 条目（feature_code 不在 city 表，固定空串）
fn row_to_city(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorldCityEntry> {
    Ok(WorldCityEntry {
        name: row.get(0)?,
        name_en: row.get(1)?,
        pinyin: row.get(2)?,
        initials: row.get(3)?,
        country: row.get(4)?,
        country_code: row.get(5)?,
        admin1: row.get(6)?,
        population: row.get(7)?,
        tz: row.get(8)?,
        lat: row.get(9)?,
        lon: row.get(10)?,
        feature_code: String::new(),
    })
}

/// geo_result/custom_city 行 → 条目（含 feature_code/population）
fn row_to_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorldCityEntry> {
    Ok(WorldCityEntry {
        name: row.get(0)?,
        name_en: row.get(1)?,
        pinyin: row.get(2)?,
        initials: row.get(3)?,
        country: row.get(4)?,
        country_code: row.get(5)?,
        admin1: row.get(6)?,
        tz: row.get(7)?,
        lat: row.get(8)?,
        lon: row.get(9)?,
        feature_code: row.get(10)?,
        population: row.get(11)?,
    })
}

/// geocode 缓存 TTL 秒（FIX014.20：base token，缺键/负值下钳 1）
fn geocode_ttl_secs() -> u64 {
    crate::static_config::Static::get()
        .base_i64("world_geocode_ttl_s")
        .max(1) as u64
}

/// 当前 Unix 秒（磁盘缓存/TTL 用；失败回退 0）
fn epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// 测试临时目录（项目根 .temp/，Drop 自动清理；不写用户临时目录）
    struct TempDir(PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn temp_dir(tag: &str) -> TempDir {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.temp/world_search")
            .join(format!("{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("临时目录");
        TempDir(dir)
    }

    fn temp_search(tag: &str) -> (WorldSearch, TempDir) {
        let dir = temp_dir(tag);
        (
            WorldSearch::with_path(dir.0.join("world_cache.sqlite")),
            dir,
        )
    }

    fn test_entry(name: &str, feature: &str, population: i64, tz: &str) -> WorldCityEntry {
        WorldCityEntry {
            name: name.to_string(),
            name_en: name.to_string(),
            pinyin: name.to_string(),
            initials: name.to_string(),
            country: "中国".to_string(),
            country_code: "CN".to_string(),
            admin1: String::new(),
            tz: tz.to_string(),
            lat: 30.0,
            lon: 120.0,
            feature_code: feature.to_string(),
            population,
        }
    }

    #[test]
    fn passes_city_filter_matrix() {
        // FIX016.17：居民点白名单 + 人口阈值
        assert!(passes_city_filter(
            &test_entry("甲", "PPL", 60_000, "Asia/Shanghai"),
            50_000
        ));
        assert!(passes_city_filter(
            &test_entry("乙", "PPLC", 50_000, "Asia/Shanghai"),
            50_000
        ));
        for feature in ["PPLA3", "PPLA4", "PPLX", "PPLL", "PPLS", "PPLF", "PPLH"] {
            assert!(
                !passes_city_filter(&test_entry("丙", feature, 200_000, "Asia/Shanghai"), 50_000),
                "{feature} 应排除"
            );
        }
        assert!(!passes_city_filter(
            &test_entry("丁", "AIRP", 200_000, "Asia/Shanghai"),
            50_000
        ));
        assert!(!passes_city_filter(
            &test_entry("戊", "PPL", 49_999, "Asia/Shanghai"),
            50_000
        ));
    }

    #[test]
    fn seed_country_admin1_consistency() {
        // FIX018.02：种子三行国家/省份与坐标/时区一致性锚定
        let (search, _dir) = temp_search("seed_geo");
        for (name, country, admin1) in [
            ("根特", "比利时", "东佛兰德省"),
            ("塞维利亚", "西班牙", "安达卢西亚"),
            ("卢塞恩", "瑞士", "卢塞恩州"),
        ] {
            let entry = search.entry_by_name(name).expect("内置城市应存在");
            assert_eq!(entry.country, country, "{name} country");
            assert_eq!(entry.admin1, admin1, "{name} admin1");
        }
    }

    #[test]
    fn local_matches_dedups_non_adjacent_same_name() {
        // FIX016.17：同名不同 rank 不相邻时仍只保留一条
        let (mut search, _dir) = temp_search("dedup_non_adjacent");
        search
            .cities
            .push(test_entry("测试同名", "PPL", 90_000, "Asia/Shanghai"));
        // 中间插入另一条命中项，确保两条同名在排序/过滤后不相邻
        search
            .cities
            .push(test_entry("测试同名中间", "PPL", 80_000, "Asia/Shanghai"));
        search
            .cities
            .push(test_entry("测试同名", "PPLC", 200_000, "Asia/Shanghai"));
        let out = search.local_matches("测试同名");
        assert_eq!(out.len(), 2, "同名去重后应保留同名与中间命中项");
        assert_eq!(out[0].name, "测试同名");
        assert_eq!(out[1].name, "测试同名中间");
        assert_eq!(
            out.iter().filter(|e| e.name == "测试同名").count(),
            1,
            "同名候选应全局去重"
        );
    }

    #[test]
    fn ascii_custom_name_keeps_name_en_on_migration() {
        // FIX018.23：ASCII 自定义名无拼音时，迁移不得把 name_en 覆盖为空
        let (search, _dir) = temp_search("ascii_migrate");
        let entry = WorldCityEntry {
            name: "Testville".to_string(),
            name_en: "Testville".to_string(),
            pinyin: String::new(),
            initials: String::new(),
            country: "中国".to_string(),
            country_code: "CN".to_string(),
            admin1: String::new(),
            feature_code: "PPL".to_string(),
            population: 90_000,
            tz: "Asia/Shanghai".to_string(),
            lat: 30.0,
            lon: 120.0,
        };
        assert!(search.add_custom(&entry));
        search.migrate_custom_cities();
        let got = search
            .custom_cities()
            .unwrap_or_default()
            .into_iter()
            .find(|e| e.name == "Testville")
            .expect("自定义城市应保留");
        assert_eq!(got.name_en, "Testville", "空拼音不得清空 name_en");
    }

    #[test]
    fn store_candidates_filters_invalid_entries() {
        // FIX016.17：落库前复滤非法 tz/坐标
        let (search, _dir) = temp_search("store_filter");
        let valid = test_entry("有效城", "PPL", 100_000, "Asia/Shanghai");
        let mut bad_tz = test_entry("坏时区", "PPL", 100_000, "Bad/Zone");
        bad_tz.tz = "Bad/Zone".to_string();
        let mut bad_lat = test_entry("坏纬度", "PPL", 100_000, "Asia/Shanghai");
        bad_lat.lat = f64::NAN;
        search.store_candidates("fixture", &[valid, bad_tz, bad_lat]);
        let cached = search.cached_any_age("fixture").expect("合法条目应落库");
        assert_eq!(cached.len(), 1);
        assert_eq!(cached[0].name, "有效城");
    }

    #[test]
    fn bad_city_row_rebuilds_from_seed() {
        // FIX016.04：单行类型损坏 → 读取失败 → 备份并按 seed 重建 city 表
        let (search, dir) = temp_search("badrow");
        let path = dir.0.join("world_cache.sqlite");
        drop(search);
        let conn = rusqlite::Connection::open(&path).expect("打开测试库");
        conn.execute("UPDATE city SET lat='bad' WHERE name='北京'", [])
            .expect("注入坏行");
        drop(conn);
        let rebuilt = WorldSearch::with_path(path);
        assert!(
            rebuilt.entry_by_name("北京").is_some(),
            "坏行应触发 seed 重建并恢复北京"
        );
        assert_eq!(rebuilt.cities.len(), CITY_SEED_COUNT as usize);
    }

    #[test]
    fn city_time_offsets_and_day_rel() {
        // PATCH001：世界时钟换算单源——+8 / -8 / +5:45 / 跨日 / 非法时区
        let utc = Utc.with_ymd_and_hms(2026, 11, 21, 12, 0, 0).unwrap();
        let local = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
        let sh = city_time("Asia/Shanghai", utc, local).expect("上海可解析");
        assert_eq!(sh.hms, "20:00:00");
        assert_eq!(sh.offset, "+8");
        assert_eq!(sh.date, "2026-11-21");
        assert_eq!(sh.weekday, "周六");
        assert_eq!(sh.day_rel, DayRel::Today);
        assert!(!sh.is_day);
        let la = city_time("America/Los_Angeles", utc, local).expect("洛杉矶可解析");
        assert_eq!(la.hms, "04:00:00");
        assert_eq!(la.offset, "-8");
        assert!(!la.is_day);
        let london = city_time("Europe/London", utc, local).expect("伦敦可解析");
        assert_eq!(london.hms, "12:00:00");
        assert!(london.is_day);
        let kathmandu = city_time("Asia/Kathmandu", utc, local).expect("加德满都可解析");
        assert_eq!(kathmandu.offset, "+5:45");
        let kiritimati = city_time("Pacific/Kiritimati", utc, local).expect("圣诞岛可解析");
        assert_eq!(kiritimati.day_rel, DayRel::Tomorrow);
        assert_eq!(kiritimati.hms, "02:00:00");
        assert!(city_time("Mars/Olympus", utc, local).is_none());
    }

    #[test]
    fn corrupt_db_is_rebuilt_from_seed() {
        // FIX013.08：损坏文件不再永久空表——临时文件 + rename 整体重建
        let dir = temp_dir("corrupt");
        let path = dir.0.join("world_cache.sqlite");
        std::fs::write(&path, b"this is not a sqlite database").expect("写坏库");
        let search = WorldSearch::with_path(path.clone());
        assert_eq!(
            search.cities.len(),
            CITY_SEED_COUNT as usize,
            "损坏库应按预置库重建"
        );
        assert_eq!(
            WorldSearch::with_path(path).cities.len(),
            CITY_SEED_COUNT as usize,
            "重建后的库应可再次正常打开"
        );
    }

    #[test]
    fn empty_city_table_is_resynced_from_seed() {
        // FIX013.08：库可打开但 city 表为空/行数不符 → 事务内从 seed 重建
        let dir = temp_dir("resync");
        let path = dir.0.join("world_cache.sqlite");
        let first = WorldSearch::with_path(path.clone());
        assert_eq!(first.cities.len(), CITY_SEED_COUNT as usize);
        let conn = rusqlite::Connection::open(&path).expect("打开城市库");
        conn.execute("DELETE FROM city", []).expect("清空 city");
        drop(conn);
        let second = WorldSearch::with_path(path);
        assert_eq!(
            second.cities.len(),
            CITY_SEED_COUNT as usize,
            "空 city 表应从 seed 恢复"
        );
    }

    #[test]
    fn schema_migration_sets_user_version_once() {
        // FIX013.28：DDL 只在 user_version<1 时执行，完成后写 1
        let dir = temp_dir("migrate");
        let path = dir.0.join("world_cache.sqlite");
        let _ = WorldSearch::with_path(path.clone());
        let conn = rusqlite::Connection::open(&path).expect("打开城市库");
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("读 user_version");
        assert_eq!(version, 1);
    }

    #[test]
    fn pinyin_and_english_aliases() {
        let (_search, _dir) = temp_search("aliases");
        assert_eq!(
            world_cities::pinyin_of("北京"),
            ("beijing".to_string(), "bj".to_string())
        );
        assert_eq!(builtin_entry("东京").expect("东京应在表").name_en, "Tokyo");
        assert_eq!(
            builtin_entry("纽约").expect("纽约应在表").name_en,
            "New York"
        );
    }

    #[test]
    fn local_search_supports_cn_en_pinyin_initials() {
        let (search, _dir) = temp_search("local");
        for q in [
            "北京", "beijing", "Beijing", "bj", "tokyo", "dongjing", "dj",
        ] {
            assert!(
                search
                    .local_matches(q)
                    .iter()
                    .any(|e| e.name == "北京" || e.name == "东京"),
                "query {q} should hit a built-in city"
            );
        }
    }

    #[test]
    fn geocode_parse_and_cache_roundtrip() {
        let (search, _dir) = temp_search("cache");
        let body = serde_json::json!({"results": [{
            "name": "苏州", "latitude": 31.3, "longitude": 120.6,
            "timezone": "Asia/Shanghai", "country": "中国", "admin1": "江苏"
        }]});
        let results = parse_geocode(&body);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].tz, "Asia/Shanghai");
        search.store_candidates("suzhou", &results);
        let cached = search.cached("suzhou").expect("缓存应命中");
        assert_eq!(cached[0].name, "苏州");
    }

    #[test]
    fn cached_any_age_survives_ttl_expiry() {
        // FIX015.09：TTL 过期后 cached 不命中，cached_any_age 仍可取旧候选
        let (search, _dir) = temp_search("cachettl");
        let body = serde_json::json!({"results": [{
            "name": "苏州", "latitude": 31.3, "longitude": 120.6,
            "timezone": "Asia/Shanghai", "country": "中国", "admin1": "江苏"
        }]});
        search.store_candidates("suzhou", &parse_geocode(&body));
        search
            .open()
            .expect("打开城市库")
            .execute("UPDATE geo_cache SET fetched_at=1 WHERE query='suzhou'", [])
            .expect("旧化缓存");
        assert!(search.cached("suzhou").is_none(), "TTL 过期应 miss");
        let stale = search.cached_any_age("suzhou").expect("忽略 TTL 应命中");
        assert_eq!(stale[0].name, "苏州");
    }

    #[test]
    fn custom_city_bad_row_returns_none_not_empty() {
        // FIX015.02：行级解码失败必须 None（bus 保留旧快照），不得 filter_map 成 Some(空)
        let (search, _dir) = temp_search("badcustom");
        search
            .open()
            .expect("打开城市库")
            .execute(
                "INSERT INTO custom_city(
                    name,name_en,pinyin,initials,country,country_code,admin1,tz,lat,lon,feature_code,population,created_at
                 ) VALUES('坏行','','','','','','','', 'bad',0,'',0,0)",
                [],
            )
            .expect("写入坏行");
        assert!(search.custom_cities().is_none(), "行级解码失败应返回 None");
    }

    #[test]
    fn same_name_dedup_and_builtin_migration_removes_custom() {
        // FIX015.11：同名内置 + custom 只留一条；迁移删除内置同名 custom
        let (search, _dir) = temp_search("dedupname");
        let beijing_custom = WorldCityEntry {
            name: "北京".to_string(),
            name_en: "Beijing".to_string(),
            pinyin: "beijing".to_string(),
            initials: "bj".to_string(),
            country: "中国".to_string(),
            country_code: "CN".to_string(),
            admin1: String::new(),
            feature_code: "PPLC".to_string(),
            population: 1,
            tz: "Asia/Shanghai".to_string(),
            lat: 39.9,
            lon: 116.4,
        };
        assert!(search.add_custom(&beijing_custom));
        assert_eq!(search.local_matches("北京").len(), 1, "同名只留一条");
        search.migrate_custom_cities();
        assert_eq!(search.local_matches("北京").len(), 1);
        assert!(
            search
                .custom_cities()
                .unwrap_or_default()
                .iter()
                .all(|e| e.name != "北京"),
            "内置同名 custom 应删除"
        );
    }

    #[test]
    fn parse_geocode_rejects_invalid_entries() {
        // FIX015.12：空名/非法 tz/越界坐标不得进入候选
        let body = serde_json::json!({"results": [
            {"name": "  ", "latitude": 1.0, "longitude": 2.0, "timezone": "Asia/Shanghai"},
            {"name": "坏tz", "latitude": 1.0, "longitude": 2.0, "timezone": "Mars/Olympus"},
            {"name": "坏纬", "latitude": 100.0, "longitude": 2.0, "timezone": "Asia/Shanghai"},
            {"name": "好城", "latitude": 1.0, "longitude": 2.0, "timezone": "Asia/Shanghai"}
        ]});
        let results = parse_geocode(&body);
        assert_eq!(results.len(), 1, "只保留合法条目");
        assert_eq!(results[0].name, "好城");
    }

    #[test]
    fn normalize_query_caps_length() {
        // FIX015.13：core 归一化先截断到 64 字符
        let long = "a".repeat(max_query_chars() + 10);
        assert_eq!(normalize_query(&long).chars().count(), max_query_chars());
    }

    #[test]
    fn custom_city_add_and_remove() {
        let (search, _dir) = temp_search("custom");
        let entry = WorldCityEntry {
            name: "测试城".to_string(),
            name_en: "Test City".to_string(),
            pinyin: "ceshicheng".to_string(),
            initials: "csc".to_string(),
            country: "测试国".to_string(),
            country_code: "TT".to_string(),
            admin1: String::new(),
            feature_code: "PPLC".to_string(),
            population: 1_000_000,
            tz: "Asia/Shanghai".to_string(),
            lat: 1.0,
            lon: 2.0,
        };
        assert!(search.add_custom(&entry));
        assert_eq!(search.custom_by_name("测试城"), Some(entry));
        let _ = search.remove_custom("测试城");
        assert!(search.custom_by_name("测试城").is_none());
    }
}

// ===== src/world_search.rs 说明区 =====
// 输入：搜索串 / geocoding JSON / 自定义城市条目；输出：WorldCityEntry 列表/缓存
// 逻辑步骤：291 城 SQLite 主表（预置 db；中文/英文/拼音/首字母）→ 未命中查 geo_cache →
//   调用方用 WeatherClient 代理通道取 geocoding JSON → parse_geocode → 落库
// 设计理由（PL028）：城市主表启动从预置 world_cache.sqlite 加载；本地主表未命中
//   都会请求 geocoding；结果落 exe 同目录 SQLite，国家过滤（CN/HK/TW/MO）在 interface；拼音由
//   pinyin crate 本地生成。
// 异常处理：SQLite 打开/写入失败仅日志并降级空；geocoding 缺字段条目跳过；
//   无结果返回空列表，不 panic。
// 关联配置：world_cache.sqlite（exe 同目录）；消费方：interface/world page/settings（pin 迁移）
