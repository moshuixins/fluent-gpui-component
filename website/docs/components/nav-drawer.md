---
title: NavDrawer
description: 承载 Nav 的 Drawer。
---

# NavDrawer

<WasmDemo component="nav-drawer" />

承载 Nav 的 Drawer。

```rust
use fluent_components::{NavDrawer, NavDrawerSize, Nav};

NavDrawer::new("nav-drawer")
    .open(true)
    .size(NavDrawerSize::Small)
    .nav(Nav::new("drawer-nav").item(NavItem::new("home", "Home")))
    .on_open_change(|open, _, _| println!("{open}"));
```

默认宽 260px；显式 small 320 / medium 592 / large 940 / full。
无标题栏、关闭按钮与分隔线；焦点陷阱、Esc、遮罩关闭与 400ms 滑入/滑出复用 Drawer。
