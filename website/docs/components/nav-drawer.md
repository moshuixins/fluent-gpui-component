---
title: NavDrawer
description: NavDrawer 把 Nav 放进 Drawer，窄屏时从侧边滑出。
---

# NavDrawer

NavDrawer 把 Nav 放进 Drawer，窄屏时从侧边滑出。

<WasmDemo component="nav-drawer" />

## 用法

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
