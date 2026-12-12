---
title: SwatchPicker
description: 色块单选组。
---

# SwatchPicker

<WasmDemo component="swatch-picker" />

色块单选组。

::: info 相关
本页代码片段也包含 ColorPicker 的用法。
:::

```rust
use fluent_components::{ColorPicker, ColorSwatch, SwatchPicker};
use gpui::hsla;

ColorPicker::new("accent").default_value(hsla(0.58, 0.7, 0.45, 1.0));
ColorSwatch::new("red", hsla(0.0, 0.8, 0.5, 1.0)).selected(true);
SwatchPicker::new("palette")
    .colors([hsla(0.0, 0.8, 0.5, 1.0), hsla(0.6, 0.8, 0.5, 1.0)])
    .selected(hsla(0.6, 0.8, 0.5, 1.0));
```

`ColorPicker` 复用 gpui-base ColorPickerState；弹层复用 Popover。
