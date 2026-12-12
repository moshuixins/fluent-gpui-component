---
title: Tabs
description: 标签页列表。
---

# Tabs

<WasmDemo component="tabs" />

标签页列表。

```rust
use fluent_components::{Tabs, TabSize, TabsAppearance};

Tabs::new("settings")
    .size(TabSize::Medium)
    .appearance(TabsAppearance::Transparent)
    .selected(0)
    .on_change(|index, _| println!("tab {index}"))
    .tab("General")
    .tab("Privacy")
    .tab("Advanced");
```

4 种 appearance：transparent / subtle / subtle-circular / filled-circular。
指示条 3px，由 strip 层统一绘制，用 300ms spring 跨 tab 滑动。
