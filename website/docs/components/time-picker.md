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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### TimePicker

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 TimePicker。 |
| `value` | `value: TimeOfDay` | 设置受控时间。 |
| `default_value` | `value: TimeOfDay` | 设置初始时间。 |
| `open` | `open: bool` | 设置受控开合状态。 |
| `default_open` | `open: bool` | 设置初始是否打开。 |
| `start_hour` | `hour: u32` | 设置可选范围的起始小时。 |
| `end_hour` | `hour: u32` | 设置可选范围的结束小时。 |
| `increment` | `minutes: u32` | 设置每次增减的分钟数。 |
| `hour_cycle` | `cycle: HourCycle` | 设置 12 或 24 小时制。 |
| `show_seconds` | `show: bool` | 是否显示秒。 |
| `freeform` | `freeform: bool` | 允许输入选项之外的值。 |
| `clearable` | `clearable: bool` | 显示清除按钮。 |
| `placeholder` | `placeholder: impl Into<SharedString>` | 设置占位文本。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `width` | `width: f32` | 设置宽度。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `format_time` | `format: impl Fn(TimeOfDay) -> String` | 格式化时间文本。 |
| `parse_time_from_string` | `parse: impl Fn(&str) -> Option<TimeOfDay> + 'static` | 从文本解析时间。 |
| `on_time_change` | `handler: impl Fn(Option<TimeOfDay>, &mut Window, &mut App)` | 时间变化回调。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |
| `on_validation_result` | `handler: impl Fn(TimePickerValidationError, &mut Window, &mut App)` | 校验结果回调。 |

#### TimeOfDay

| 方法 | 参数 | 说明 |
|---|---|---|
| `new -> Option<Self>` | `hour: u32`<br>`minute: u32` | 创建 TimeOfDay。 |
| `new_with_seconds -> Option<Self>` | `hour: u32`<br>`minute: u32`<br>`second: u32` | 创建包含秒的时间。 |
| `hour -> u32` | — | 获取小时。 |
| `minute -> u32` | — | 获取分钟。 |
| `second -> u32` | — | 获取秒。 |
| `total_minutes -> u32` | — | 转换为当天总分钟数。 |
| `from_total_minutes -> Option<Self>` | `minutes: u32` | 从当天总分钟数创建时间。 |
| `format_time -> String` | `cycle: HourCycle`<br>`show_seconds: bool` | 按 12/24 小时制格式化;show_seconds 决定是否带秒。 |

### 参数

#### HourCycle

小时制。对应 Fluent 的 hourCycle。

| 取值 | 说明 |
|---|---|
| `H11` | 0-11 + AM/PM。 |
| `H12` | 1-12 + AM/PM。 |
| `H23`（默认） | 0-23(默认)。 |
| `H24` | 1-24。 |

#### TimePickerValidationError

文本校验失败原因。

| 取值 | 说明 |
|---|---|
| `InvalidInput` | 输入无法解析。 |
| `OutOfBounds` | 超出可选范围。 |
| `RequiredInput` | 必填项为空。 |
