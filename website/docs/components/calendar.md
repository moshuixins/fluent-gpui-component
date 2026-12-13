---
title: Calendar
description: Calendar 是日历，可以在日、月、年三个视图之间切换。
---

# Calendar

Calendar 是日历，可以在日、月、年三个视图之间切换。

<WasmDemo component="calendar" />

## 用法

```rust
use fluent_components::{
    Calendar, CalendarDate, CalendarLayout, CalendarView,
};

let today = CalendarDate::new(2026, 12, 12).unwrap();

Calendar::new("date")
    .today(today)
    .default_displayed_date(today)
    .default_value(today)
    .layout(CalendarLayout::SideBySide)
    .default_view(CalendarView::Day);
```

### 布局

| layout | 行为 |
|---|---|
| legacy | 单视图，day / month / year 通过 header 切换 |
| sideBySide | day 网格 + 1px 分隔线 + month 网格并排 |
| overlay | header 在 day / month 间切换 |
| auto | 窗口宽度 < 440px 时自动退化为 overlay |

### 约束

- `min` / `max` / `restricted`：月份格、年份格与日期格按边界禁用，不可点击、禁用配色、`aria-disabled`。
- `work_week_days` + `date_range_type`：支持 Day / Week / WorkWeek / Month。
- `first_day_of_week` / `first_week_of_year` / `show_week_numbers`。

### 读屏与格式化

```rust
use fluent_components::{CalendarStrings, CalendarFormatters};

Calendar::new("date").strings(CalendarStrings {
    week_number_format_string: "第 {0} 周".into(),
    selected_date_format_string: "已选择 {0}".into(),
    today_date_format_string: "今天 {0}".into(),
    ..CalendarStrings::default()
});
```

支持 `formatDay` / `formatMonth` / `formatYear` / `formatMonthDayYear` / `formatMonthYear`。
`get_marked_days(start, end)` 返回标记日期，显示 4px 圆点并追加 `day_marked_aria_label`。

### 键盘

方向键、Home/End、PageUp/Down 跨月/年移动；Enter/Space 选择；跨月自动翻页并移交焦点。
`all_focusable(true)` 时禁用格仍可 Tab 聚焦。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Calendar

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Calendar。 |
| `value` | `value: CalendarDate` | 设置受控选中日期。 |
| `default_value` | `value: CalendarDate` | 设置初始选中日期。 |
| `displayed_date` | `date: CalendarDate` | 设置当前显示的月份。 |
| `default_displayed_date` | `date: CalendarDate` | 设置初始显示的月份。 |
| `today` | `today: CalendarDate` | 设置“今天”的日期。 |
| `view` | `view: CalendarView` | 设置当前视图。 |
| `default_view` | `view: CalendarView` | 设置初始视图。 |
| `layout` | `layout: CalendarLayout` | 布局：legacy(默认)/ auto / sideBySide / overlay。 |
| `date_range_type` | `range_type: DateRangeType` | 设置日期选择范围。 |
| `min_date` | `min: CalendarDate` | 设置最早可选日期。 |
| `max_date` | `max: CalendarDate` | 设置最晚可选日期。 |
| `restricted_dates` | `dates: impl IntoIterator<Item = CalendarDate>` | 设置不可选的日期列表。 |
| `work_week_days` | `days: impl IntoIterator<Item = DayOfWeek>` | 设置工作周包含哪几天。 |
| `first_day_of_week` | `day: DayOfWeek` | 设置一周的第一天。 |
| `first_week_of_year` | `week: FirstWeekOfYear` | 设置一年的第一周规则。 |
| `show_week_numbers` | `show: bool` | 是否显示周数。 |
| `show_six_weeks` | `show: bool` | 固定显示六周。 |
| `show_go_to_today` | `show: bool` | 是否显示“今天”按钮。 |
| `show_close_button` | `show: bool` | 是否显示关闭按钮。 |
| `month_picker_visible` | `visible: bool` | 是否允许进入月份选择器(isMonthPickerVisible)。 |
| `all_focusable` | `all_focusable: bool` | 让所有日期/月份/年份格子都可 Tab 聚焦，包括禁用项(allFocusable)。 |
| `strings` | `strings: CalendarStrings` | 本地化文案(strings)。 |
| `formatters` | `formatters: CalendarFormatters` | 日期格式化覆盖(dateTimeFormatter / formatters)。 |
| `get_marked_days` | `handler: impl Fn(CalendarDate, CalendarDate) -> Vec<CalendarDate> + 'static` | 标记日期。对应 Fluent getMarkedDays(startingDate, endingDate):回调收到 当前网格的首尾日期，返回需要显示标记点的日期。 |
| `highlight_current_month` | `highlight: bool` | 高亮当前月份。 |
| `highlight_selected_month` | `highlight: bool` | 高亮选中的月份。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_select_date` | `handler: impl Fn(CalendarDate, Vec<CalendarDate>, &mut Window, &mut App)` | 选择日期回调。 |
| `on_navigate_date` | `handler: impl Fn(CalendarDate, &mut Window, &mut App)` | 切换显示月份的回调。 |
| `on_view_change` | `handler: impl Fn(CalendarView, &mut Window, &mut App)` | 视图切换回调。 |
| `on_dismiss` | `handler: impl Fn(&mut Window, &mut App)` | 关闭回调。 |

#### CalendarFormatters

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 CalendarFormatters。 |
| `format_day` | `formatter: impl Fn(CalendarDate) -> SharedString + 'static` | 日格显示的数字/文本(formatDay)。 |
| `format_month` | `formatter: impl Fn(CalendarDate, &CalendarStrings) -> SharedString + 'static` | 月份格的读屏名称(formatMonth)。 |
| `format_year` | `formatter: impl Fn(CalendarDate) -> SharedString + 'static` | 年份格与月份视图标题(formatYear)。 |
| `format_month_day_year` | `formatter: impl Fn(CalendarDate, &CalendarStrings) -> SharedString + 'static` | 日格的读屏名称(formatMonthDayYear)。 |
| `format_month_year` | `formatter: impl Fn(CalendarDate, &CalendarStrings) -> SharedString + 'static` | 日视图标题与日/月网格的读屏名称(formatMonthYear)。 |

### 类型

#### CalendarStrings

日历文案。对应 Fluent 的 CalendarStrings。

| 字段 | 类型 |
|---|---|
| `months` | `[SharedString; 12]` |
| `short_months` | `[SharedString; 12]` |
| `days` | `[SharedString; 7]` |
| `short_days` | `[SharedString; 7]` |
| `go_to_today` | `SharedString` |
| `previous_month` | `SharedString` |
| `next_month` | `SharedString` |
| `previous_year` | `SharedString` |
| `next_year` | `SharedString` |
| `previous_years` | `SharedString` |
| `next_years` | `SharedString` |
| `close` | `SharedString` |
| `calendar` | `SharedString` |
| `week_number_format_string` | `SharedString` |
| `selected_date_format_string` | `SharedString` |
| `today_date_format_string` | `SharedString` |
| `month_picker_header_aria_label` | `SharedString` |
| `year_picker_header_aria_label` | `SharedString` |
| `day_marked_aria_label` | `SharedString` |

### 参数

#### CalendarLayout

布局。对应新版 Calendar preview 的 layout。

| 取值 | 说明 |
|---|---|
| `Legacy`（默认） | 兼容层布局：day 网格 + 可切换的 month/year 视图。 |
| `Auto` | 自动：宽度 ≥ 440px 时 side-by-side,窄于 440px 时退化为 overlay。 |
| `SideBySide` | day 与 month 两个选择器并排，中间分隔线。 |
| `Overlay` | day / month 只显示一个，由 header 切换(view)。 |

#### CalendarView

当前选择器视图。对应 view / defaultView 与新版 Calendar 的 day/month/year picker。

| 取值 | 说明 |
|---|---|
| `Day`（默认） | 按天。 |
| `Month` | 按月。 |
| `Year` | 按年。 |

#### DateRangeType

选择模式。对应 Fluent 的 dateRangeType。

| 取值 | 说明 |
|---|---|
| `Day`（默认） | 按天。 |
| `Week` | 按周。 |
| `WorkWeek` | 按工作周。 |
| `Month` | 按月。 |

#### DayOfWeek

星期。对应 Fluent 的 DayOfWeek。

| 取值 | 说明 |
|---|---|
| `Sunday`（默认） | 周日。 |
| `Monday` | 周一。 |
| `Tuesday` | 周二。 |
| `Wednesday` | 周三。 |
| `Thursday` | 周四。 |
| `Friday` | 周五。 |
| `Saturday` | 周六。 |

#### FirstWeekOfYear

一年第一周的判定。对应 Fluent 的 FirstWeekOfYear。

| 取值 | 说明 |
|---|---|
| `FirstDay`（默认） | 包含 1 月 1 日的那一周。 |
| `FirstFullWeek` | 第一个完整周。 |
| `FirstFourDayWeek` | 第一个至少四天的周。 |
