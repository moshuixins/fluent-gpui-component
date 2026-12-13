---
title: DatePicker
description: DatePicker 由输入框和日历弹层组成，用来选择日期。
---

# DatePicker

DatePicker 由输入框和日历弹层组成，用来选择日期。

<WasmDemo component="date-picker" />

## 用法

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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### DatePicker

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 DatePicker。 |
| `value` | `value: CalendarDate` | 设置受控日期。 |
| `default_value` | `value: CalendarDate` | 设置初始日期。 |
| `open` | `open: bool` | 设置日历弹层的受控开合状态。 |
| `default_open` | `open: bool` | 设置日历弹层初始是否打开。 |
| `placeholder` | `placeholder: impl Into<SharedString>` | 设置占位文本。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 标记为校验失败。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
| `width` | `width: f32` | 设置宽度。 |
| `underlined` | `underlined: bool` | Fluent 兼容别名：下划线外观。 |
| `borderless` | `borderless: bool` | Fluent 兼容别名：无可见描边(使用 filled-lighter 底)。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `today` | `today: CalendarDate` | 设置“今天”的日期。 |
| `min_date` | `min: CalendarDate` | 设置最早可选日期。 |
| `max_date` | `max: CalendarDate` | 设置最晚可选日期。 |
| `restricted_dates` | `dates: impl IntoIterator<Item = CalendarDate>` | 设置不可选日期。 |
| `first_day_of_week` | `day: DayOfWeek` | 设置一周的第一天。 |
| `first_week_of_year` | `week: FirstWeekOfYear` | 设置一年的第一周规则。 |
| `show_week_numbers` | `show: bool` | 是否显示周数。 |
| `highlight_current_month` | `highlight: bool` | 高亮当前月份。 |
| `highlight_selected_month` | `highlight: bool` | 高亮选中的月份。 |
| `show_go_to_today` | `show: bool` | 是否显示“今天”按钮。 |
| `show_close_button` | `show: bool` | 是否显示关闭按钮。 |
| `is_month_picker_visible` | `visible: bool` | 是否允许进入月份选择器，默认 true。 |
| `all_focusable` | `all_focusable: bool` | 日历中所有日期/月份格子都可聚焦，包括禁用项。 |
| `strings` | `strings: CalendarStrings` | 日历本地化文案(strings)。 |
| `positioning` | `positioning: DatePickerPositioning` | 弹层定位(positioning)。 |
| `calendar_props` | `customizer: impl Fn(Calendar) -> Calendar + 'static` | 在内部 Calendar 构建后做最后定制，等价 calendarProps。 |
| `text_field` | `builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static` | 替换输入框外观(textField 槽)。自定义字段自行负责显示值；选择结果仍通过 on_select_date 回传。 |
| `allow_text_input` | `allow: bool` | 允许直接输入日期文本;Enter / 失焦时用 parse_date_from_string 校验。 |
| `inline_popup` | `inline: bool` | 日历直接排在输入框下方，不使用浮层(inlinePopup)。 |
| `required` | `required: bool` | 必填：空输入失焦/提交时上报 RequiredInput。 |
| `open_on_click` | `open_on_click: bool` | 点击输入框是否打开弹层，默认 true(openOnClick)。 |
| `disable_auto_focus` | `disable: bool` | 打开时不自动把焦点移入日历(disableAutoFocus)。 |
| `initial_picker_date` | `date: CalendarDate` | 日历初始显示月份(initialPickerDate)。 |
| `format_date` | `format: impl Fn(CalendarDate) -> String` | 格式化日期文本。 |
| `parse_date_from_string` | `parse: impl Fn(&str) -> Option<CalendarDate> + 'static` | 解析日期文本。 |
| `on_select_date` | `handler: impl Fn(CalendarDate, &mut Window, &mut App)` | 选择日期回调。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |
| `on_validation_result` | `handler: impl Fn(DatePickerValidationError, &mut Window, &mut App)` | 校验结果回调。 |

#### DatePickerPositioning

| 方法 | 参数 | 说明 |
|---|---|---|
| `anchor -> gpui::Anchor` | — | 设置浮层锚点。 |

### 类型

#### DatePickerPositioning

弹层定位。对应 Fluent 的 positioning。

| 字段 | 类型 |
|---|---|
| `position` | `DatePickerPosition` |
| `align` | `DatePickerAlign` |
| `offset` | `f32` |

### 参数

#### DatePickerPosition

弹层相对输入框的位置。对应 positioning.position。

| 取值 | 说明 |
|---|---|
| `Below`（默认） | 位于下方。 |
| `Above` | 位于上方。 |
| `Before` | 位于前面。 |
| `After` | 位于后面。 |

#### DatePickerAlign

弹层对齐。对应 positioning.align。

| 取值 | 说明 |
|---|---|
| `Start`（默认） | 位于起始侧。 |
| `Center` | 居中。 |
| `End` | 位于末尾侧。 |

#### DatePickerValidationError

文本输入校验失败的原因。对应 DatePicker 的 onValidationResult。

| 取值 | 说明 |
|---|---|
| `InvalidInput` | 输入无法解析。 |
| `OutOfBounds` | 超出可选范围。 |
| `RequiredInput` | 必填项为空。 |
