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
