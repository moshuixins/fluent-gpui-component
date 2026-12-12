---
title: 日期与时间
description: Calendar、DatePicker 与 TimePicker。
---

# 日期与时间

## Calendar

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

## DatePicker

```rust
use fluent_components::{DatePicker, DatePickerPosition, CalendarDate};

DatePicker::new("birthday")
    .default_value(CalendarDate::new(2026, 12, 12).unwrap())
    .placeholder("Pick a date")
    .allow_text_input(true)
    .inline_popup(false);
```

- 输入提交/失焦校验：required、invalid、min/max 越界。
- Popup 复用 Popover + Calendar，带退场淡出。
- `inlinePopup(true)` 直接排在输入框下方。
- `positioning(position, align, offset)`、`openOnClick`、`disableAutoFocus`。
- `calendarProps` 可定制内嵌 Calendar，`textField` 可替换输入框。
- `strings` / `onSelectDate` / `onOpenChange` / `onValidationResult`。

## TimePicker

```rust
use fluent_components::{HourCycle, TimeOfDay, TimePicker};

TimePicker::new("alarm")
    .default_value(TimeOfDay::new(9, 30).unwrap())
    .start_hour(8)
    .end_hour(18)
    .increment(30)
    .hour_cycle(HourCycle::H23)
    .show_seconds(false)
    .freeform(true)
    .clearable(true);
```

复用 Combobox 输入与下拉；自由输入按 Enter 解析并校验范围。

`dateAnchor` 不适用：本库 TimePicker 只有时间模型，没有可锚定日期；`onTimeChange` 返回 `Option<TimeOfDay>`。

## 平台说明

- 无 DOM portal：不暴露 DatePicker `mountNode`。
- 无 `aria-live`：Calendar 的读屏播报用网格/单元格 aria-label 替代。
