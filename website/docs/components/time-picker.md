---
title: TimePicker
description: TimePicker 用来选时间，可以直接输入，也可以从下拉列表里选。
---

# TimePicker

TimePicker 用来选时间，可以直接输入，也可以从下拉列表里选。

<WasmDemo component="time-picker" />

## 用法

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
