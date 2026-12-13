---
title: Drawer
description: Drawer 从窗口边缘滑出，用来放设置或次要内容。
---

# Drawer

Drawer 从窗口边缘滑出，用来放设置或次要内容。

<WasmDemo component="drawer" />

## 用法

```rust
use fluent_components::{Drawer, DrawerPosition, DrawerSize};

Drawer::new("settings-drawer")
    .open(open)
    .position(DrawerPosition::End)
    .size(DrawerSize::Medium)
    .title("Settings")
    .separator(true)
    .child(Text::new("Drawer body"));
```

- start / end / bottom；small 320 / medium 592 / large 940 / full
- 焦点陷阱、Esc、遮罩关闭、焦点归还
- 400ms 滑入；关闭时 400ms 滑出 + 遮罩淡出后卸载
- 滑动用 inset 模拟 transform
