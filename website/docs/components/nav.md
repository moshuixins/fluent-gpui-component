---
title: Nav
description: Fluent 导航与分类。
---

# Nav

<WasmDemo component="nav" />

Fluent 导航与分类。

```rust
use fluent_components::{Nav, NavCategory, NavItem};

Nav::new("app-nav")
    .default_selected_value("home")
    .item(NavItem::new("home", "Home").icon(Icon::new(IconName::Checkmark)))
    .category(
        NavCategory::new("files", "Files")
            .item(NavItem::new("recent", "Recent"))
            .item(NavItem::new("shared", "Shared")),
    )
    .on_select(|value, _, _| println!("{value}"));
```

默认 `tabbable(false)`：单一 Tab 停靠点 + Up/Down/Home/End 移动、Left/Right 展开/收起分类。
`tabbable(true)` 时每项进入 Tab 序。`max_items` / `collapse_width` 把多余根级条目收进 More 菜单。
