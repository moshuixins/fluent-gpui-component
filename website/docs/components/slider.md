---
title: Slider
description: Slider 是单值滑块。
---

# Slider

Slider 是单值滑块。

<WasmDemo component="slider" />

::: info 相关
示例里也用到 RangeSlider。
:::

## 用法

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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Slider

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Slider。 |
| `size` | `size: SliderSize` | 设置尺寸。 |
| `vertical` | `vertical: bool` | 使用纵向布局。 |
| `length` | `length: f32` | 设置长度。 |
| `min` | `min: f32` | 设置最小值。 |
| `max` | `max: f32` | 设置最大数量。 |
| `step` | `step: f32` | 设置步长。 |
| `value` | `value: f32` | 设置受控值。 |
| `default_value` | `value: f32` | 设置初始值。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_change` | `handler: impl Fn(f32, &mut Window, &mut App)` | 值变化回调。 |
| `on_release` | `handler: impl Fn(f32, &mut Window, &mut App)` | 释放回调。 |

### 参数

#### SliderSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
