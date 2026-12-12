---
title: 选择
description: Checkbox、Switch、Radio、Select、Dropdown、Combobox、TagPicker、Slider 与 Rating。
---

# 选择

## Checkbox

```rust
use fluent_components::{Checkbox, Checked, CheckboxSize};
use fluent_base::ControlSize;

Checkbox::new("terms")
    .label("Accept terms")
    .checked(Checked::Checked)
    .size(CheckboxSize::Medium);
```

三态：`Checked::Unchecked` / `Checked::Checked` / `Checked::Mixed`。`Mixed` 显示减号。
`on_change` 接收切换后的 `Checked`。

## Switch

```rust
use fluent_components::{Switch, SwitchSize};

Switch::new("wifi")
    .label("Wi-Fi")
    .checked(true)
    .size(SwitchSize::Medium)
    .on_change(|on, _| println!("{on}"));
```

尺寸 small 32×16 / medium 40×20；thumb 200ms spring 过渡。

## Radio / RadioGroup

```rust
use fluent_components::{Radio, RadioGroup};

RadioGroup::new("plan")
    .value("pro")
    .on_change(|value, _| println!("{value}"))
    .child(Radio::new("free").value("free").label("Free"))
    .child(Radio::new("pro").value("pro").label("Pro"));
```

RadioGroup 是单一 Tab 停靠点，方向键循环，Space 选择。

## Select

```rust
use fluent_components::{Select, SelectOption};

Select::new("fruit")
    .option(SelectOption::new("apple", "Apple"))
    .option(SelectOption::new("banana", "Banana"))
    .value("apple")
    .on_change(|value, _, _| println!("{value}"));
```

自绘 Listbox：4px 圆角、shadow16、宽度跟随触发器；Down/Up、Home/End、字母跳转、Enter 提交、Esc 取消。

## Dropdown

```rust
use fluent_components::Dropdown;

Dropdown::new("tags")
    .option("design", "Design")
    .option("code", "Code")
    .multiselect(true)
    .clearable(true);
```

单选提交后关闭；多选保持展开；分组使用 `OptionGroup` / `Divider`。

## Combobox

可编辑输入 + Listbox：

```rust
use fluent_components::Combobox;

Combobox::new("city")
    .option("seattle", "Seattle")
    .option("shanghai", "Shanghai")
    .on_change(|text, _, _| { /* 由调用方过滤 */ });
```

`multiselect`、`freeform`、`clearable`；Down/Up 移动、Enter 提交、Esc 恢复输入。

## TagPicker

```rust
use fluent_components::{TagPicker, TagPickerSelectionMode};

TagPicker::new("people")
    .option("ada", "Ada Lovelace")
    .option("grace", "Grace Hopper")
    .selection_mode(TagPickerSelectionMode::Multiselect);
```

选中项以 Tag 排在输入框内；输入过滤由 `on_change` 驱动。

## Slider / RangeSlider

```rust
use fluent_components::{RangeSlider, RangeSliderValue, Slider, SliderSize};

Slider::new("volume")
    .min(0.0)
    .max(100.0)
    .value(60.0)
    .size(SliderSize::Medium);

RangeSlider::new("price")
    .min(0.0)
    .max(1000.0)
    .default_value(RangeSliderValue { start: 200.0, end: 700.0 });
```

方向键步进、Home/End、PageUp/Down；RangeSlider 按最近拇指拾取并保持 start ≤ end。

## Rating / RatingDisplay

```rust
use fluent_components::{Rating, RatingDisplay, RatingSize};

Rating::new("score")
    .value(3.5)
    .step(0.5)
    .size(RatingSize::Medium)
    .on_change(|value, _, _| println!("{value}"));

RatingDisplay::new("average", 4.3).count(128);
```

Rating 使用 canvas 五角星，点击按指针横向位置取整/半星；RatingDisplay 按 value 小数比例裁剪填充。

## 键盘与无障碍

| 组件 | 键盘 | 语义 |
|---|---|---|
| Checkbox | Space | CheckBox，checked/mixed |
| Switch | Space | Switch，checked |
| RadioGroup | 方向键循环 | RadioGroup / RadioButton |
| Select / Dropdown | Down/Up/Home/End/Enter/Esc | ComboBox / ListBox / Option |
| Combobox | 输入 + Down/Up/Enter/Esc | ComboBox |
| Slider | 方向键/Home/End/PageUp/Down | Slider |
| Rating | 方向键按 step、Home/End | Slider |
