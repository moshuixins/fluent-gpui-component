---
title: Popover
description: Popover 是挂在触发器旁边的浮层，点击或悬停都可以打开。
---

# Popover

Popover 是挂在触发器旁边的浮层，点击或悬停都可以打开。

<WasmDemo component="popover" />

## 用法

```rust
use fluent_components::{Button, Popover, PopoverAppearance};

Popover::new("settings-popover")
    .appearance(PopoverAppearance::Normal)
    .with_arrow(true)
    .trigger(|open, _, _| {
        Button::new("settings")
            .label(if open { "Close" } else { "Open" })
            .into_any_element()
    })
    .content(|_, _| Text::new("Popover content").into_any_element());
```

- 4px 圆角、1px 透明描边、shadow16、6/8px 箭头
- trigger 点击、Esc、外部点击关闭；受控/非受控 250ms 淡出
- `size` 12/16/20、`padding`、`offset`、`anchor`
- 无 transform：10px 位移入场不可实现，改为淡入
