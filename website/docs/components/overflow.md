---
title: Overflow
description: 自动收纳溢出的项。
---

# Overflow

<WasmDemo component="overflow" />

自动收纳溢出的项。

```rust
use fluent_components::{Overflow, OverflowAxis, OverflowItem};

Overflow::new("toolbar-overflow")
    .overflow_axis(OverflowAxis::Horizontal)
    .padding(10.0)
    .item(OverflowItem::new("cut", "Cut").group_id("clipboard"))
    .item(OverflowItem::new("copy", "Copy").group_id("clipboard"))
    .item(OverflowItem::new("paste", "Paste").group_id("clipboard"))
    .group_label("clipboard", "Clipboard");
```

自动测量可用空间，放不下的项收进尾部 MoreHorizontal 菜单：

- `overflow_direction` start / end
- `minimum_visible`、`measure_gap`、`has_hidden_items`
- `menu_content` 自定义菜单
- `grouped_menu_content` 接收按 `group_id` 聚合的列表
- `OverflowHandle::update_overflow()` 命令式重算
- `on_overflow_change` 上报 `hasOverflow`
