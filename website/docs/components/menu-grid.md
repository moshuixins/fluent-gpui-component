---
title: MenuGrid
description: MenuGrid 用网格排列菜单项，同一行里的单元格可以宽度不同。
---

# MenuGrid

MenuGrid 用网格排列菜单项，同一行里的单元格可以宽度不同。

<WasmDemo component="menu-grid" />

## 用法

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
