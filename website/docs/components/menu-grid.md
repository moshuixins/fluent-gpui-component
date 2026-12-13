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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### MenuGrid

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 MenuGrid。 |
| `item` | `item: MenuGridItem` | 添加一项。 |
| `items` | `items: I`<br>`I: IntoIterator<Item = MenuGridItem>` | 批量添加项。 |
| `group` | `group: MenuGridGroup` | 添加一组。 |
| `row` | `row: MenuGridRow` | 追加一行可包含多个单元格的非对称网格。 |
| `circular` | `circular: bool` | 首尾方向键是否循环。对应 circular。 |

#### MenuGridGroup

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `header: impl Into<SharedString>` | 创建 MenuGridGroup。 |
| `item` | `item: MenuGridItem` | 添加一项。 |
| `items` | `items: I`<br>`I: IntoIterator<Item = MenuGridItem>` | 批量添加项。 |
| `row` | `row: MenuGridRow` | 添加一行。 |

#### MenuGridRow

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 MenuGridRow。 |
| `cell` | `cell: MenuGridCell` | 添加一个单元格。 |
| `cells` | `cells: I`<br>`I: IntoIterator<Item = MenuGridCell>` | 批量添加单元格。 |

#### MenuGridCell

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `item: MenuGridItem` | 创建 MenuGridCell。 |
| `span` | `span: u16` | 横向占位权重(默认 1)。同一行内按 span 比例分配宽度。 |

#### MenuGridItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `label: impl Into<SharedString>` | 创建 MenuGridItem。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `sub_text` | `text: impl Into<SharedString>` | 设置副文本。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `first_sub_action` | `action: impl IntoElement` | 设置第一段操作。 |
| `second_sub_action` | `action: impl IntoElement` | 设置第二段操作。 |
| `submenu` | `submenu: Menu` | 子菜单，渲染为行尾「⋯」触发器。对应 Fluent 的 firstSubAction 子菜单。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |
