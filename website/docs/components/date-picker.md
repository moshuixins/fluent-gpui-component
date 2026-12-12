---
title: DatePicker
description: 带输入框与弹出日历的日期选择。
---

# DatePicker

<WasmDemo component="date-picker" />

带输入框与弹出日历的日期选择。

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
