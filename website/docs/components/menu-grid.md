---
title: MenuGrid
description: 网格菜单与非对称行。
---

# MenuGrid

<WasmDemo component="menu-grid" />

网格菜单与非对称行。

```rust
use fluent_components::{
    MenuGrid, MenuGridCell, MenuGridGroup, MenuGridItem, MenuGridRow,
};

MenuGrid::new("commands")
    .group(
        MenuGridGroup::new("Edit")
            .row(
                MenuGridRow::new()
                    .cell(MenuGridCell::new(MenuGridItem::new("Cut")))
                    .cell(MenuGridCell::new(MenuGridItem::new("Copy"))),
            ),
    );
```

- `MenuGridCell::span(n)` 支持非对称网格
- 方向键跨行/跨格，Home/End，首字母跳转，Enter/Space 激活
- 子菜单用 MoreHorizontal 触发器；组头 32px
