---
title: SwatchPicker
description: SwatchPicker 是一组色块，用来在固定颜色里选一个。
---

# SwatchPicker

SwatchPicker 是一组色块，用来在固定颜色里选一个。

<WasmDemo component="swatch-picker" />

::: info 相关
示例里也用到 ColorPicker。
:::

## 用法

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
