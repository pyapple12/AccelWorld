# i18n 词条分类清单（PL038）

> 每个 key 只归一类；`build.rs` 以 `zh-CN.json` 为 key 单一来源，`en-US.json` 必须同集合。

## label（界面标签 / 标题 / 状态词）

`app.name`, `window.title`, `common.delete`, `common.add`, `common.search`, `common.loading`, `common.day_unit`, `common.lunar`, `common.phase`, `common.wealth`, `common.do`, `common.avoid`, `common.accel`, `common.real`, `common.rate`, `common.today`, `common.yesterday`, `common.tomorrow`, `common.unknown`, `common.time`, `common.label`, `nav.clock`, `nav.countdown`, `nav.world`, `nav.weather`, `nav.alarm`, `nav.settings`, `page.clock`, `page.countdown`, `page.world`, `page.weather`, `page.alarm`, `page.settings`, `clock.reading`, `clock.lunar_short`, `clock.lunar_ellipsis`, `clock.lunar_full`, `clock.list_more`, `clock.week`, `clock.day_prefix`, `clock.day_suffix`, `clock.accel`, `clock.real`, `alarm.hero_label`, `alarm.remaining`, `alarm.no_quick`, `alarm.quick_add`, `alarm.repeat_once`, `alarm.repeat_mon`, `alarm.repeat_tue`, `alarm.repeat_wed`, `alarm.repeat_thu`, `alarm.repeat_fri`, `alarm.repeat_sat`, `alarm.repeat_sun`, `alarm.field_label`, `alarm.field_time`, `alarm.add`, `alarm.default_label`, `alarm.notify_title`, `alarm.notify_time_up`, `countdown.cta`, `countdown.festivals`, `countdown.hero`, `countdown.due`, `countdown.remaining`, `countdown.ended`, `countdown.spring`, `countdown.field_name`, `countdown.field_at`, `countdown.add`, `world.add_title`, `world.search`, `weather.week_7`, `weather.week_6`, `weather.week_5`, `weather.week_4`, `weather.week_3`, `weather.week`, `weather.feels`, `weather.humidity`, `weather.wind`, `weather.temp`, `weather.hourly`, `settings.theme`, `settings.theme_value`, `settings.reduce_motion`, `settings.proxy`, `settings.proxy_server`, `settings.language`, `settings.language_system`, `settings.language_zh`, `settings.language_en`, `settings.about`, `settings.version`, `settings.source`, `settings.font`, `settings.brand`, `tray.show`, `tray.hide`, `tray.quit`

## data（带参数据格式）

`alarm.ring_at`, `alarm.ring_at_none`, `alarm.quick_minutes`, `alarm.quick_hour`, `world.tz`, `world.pop_wan`, `world.pop_k`, `tray.rate`, `tray.tooltip`, `rate.quant`, `rate.quant_year`, `toast.weather_failed`

## digit（数字槽 / 数字单位）

无独立词条；数字一律走 `InkKind::Digits` 与 `digits` 槽，语言不改变槽宽。

## tooltip

`common.close`, `common.click_to_close`, `nav.settings_tooltip`, `alarm.delete`, `alarm.delete_armed`, `countdown.delete`, `countdown.delete_armed`, `countdown.spring_tooltip`, `world.pin`, `world.remove`, `world.remove_armed`

## placeholder

`alarm.field_label_ph`, `countdown.field_name_ph`, `settings.proxy_ph`, `world.search_ph`

## error

`common.input_error`, `alarm.err_time`, `alarm.err_limit`, `alarm.err_dup`, `alarm.err_input`, `countdown.err_name_empty`, `countdown.err_dup`, `countdown.err_not_yet`, `countdown.err_local_missing`, `countdown.err_time_empty`, `countdown.err_bad_format`, `countdown.err_input`, `error.save_failed`, `error.network`, `error.invalid_input`, `error.city_not_found`, `error.duplicate_alarm`, `error.countdown_past`, `error.unknown`, `notify.save_failed_title`, `notify.save_failed_body`, `toast.save_failed_title`, `toast.save_failed_body`

## empty

`alarm.empty_title`, `alarm.empty_body`, `countdown.empty_title`, `countdown.empty_body`, `world.empty_title`, `world.empty_body`, `weather.empty_title`, `weather.empty_body`, `weather.loading_title`, `weather.loading_body`

## 英文长度预算（摘录）

| 区域       | 上限     | 现行值                                                                         |
| ---------- | -------- | ------------------------------------------------------------------------------ |
| Dock 五页  | ≤8 字符  | Clock / Timer / World / Weather / Alarm                                        |
| Dock 齿轮  | 单词     | Setup（tooltip Settings）                                                      |
| 页标题     | ≤12 字符 | Clock / Countdown / World Clock / Weather / Alarms / Settings                  |
| 闹钟圆钮   | ≤2 字符  | 1x / Mo / Tu / We / Th / Fr / Sa / Su                                          |
| 快捷闹钟   | ≤6 字符  | 15 min / 30 min / 1 h / 2 h                                                    |
| 天气城市名 | ≤10 字符 | 28→20→16 字号跌落；超过 10 字符省略 + hover 全名                               |
| 天气指标   | ≤8 字符  | Feels / Humidity / Wind                                                        |
| 设置行     | 单行 ≤16 | Theme / Language / Reduce motion / Use proxy / About / Version / Source / Font |
| 倒计时单位 | ≤1 字符  | d                                                                              |
| 空态       | ≤3 词    | No alarms / Create one below                                                   |
| 错误       | ≤4 词    | Save failed / Network unavailable / City not found                             |
| 搜索占位   | ≤16 字符 | CN / EN / Pinyin                                                               |

## 公共节日英文表

`rs/config/static/holidays_en.json` 只译公共/常见节日，全部用短词以适配倒计时节日条：

`元旦 New Year` / `春节 Spring` / `元宵节 Lantern` / `清明节 Qingming` / `劳动节 Labor` / `端午节 Duanwu` / `七夕 Qixi` / `中元节 Ghost` / `中秋节 Autumn` / `重阳节 Double 9` / `腊八节 Laba` / `小年 Xiaonian` / `除夕 NY Eve`。

节气、初几、月相、财神方向仍回退中文。

## 回退约定

- 选中语言缺 key → `zh-CN`；两边都缺 → 返回 key 本身并 `warn`。
- 用户输入（闹钟标签 / 倒计时名称 / 自定义城市）不翻译。
- 农历 / 节气 / 初几 / 月相 / 财神方向：无英文 API，整串保留中文。
- 世界搜索弹层：英文隐藏 `country` / `admin1`（只有中文列），大洲用英文名。
