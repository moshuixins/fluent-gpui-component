---
title: RangeSlider
description: RangeSlider 有两个滑块，用来选择一个区间。
---

# RangeSlider

RangeSlider 有两个滑块，用来选择一个区间。

<WasmDemo component="range-slider" />

::: info 相关
示例里也用到 Slider。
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
