---
title: TimePicker
description: 时间输入与下拉。
---

# TimePicker

<WasmDemo component="time-picker" />

时间输入与下拉。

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
