---
title: 数据
description: List、Table、Overflow、Carousel 与 MenuGrid。
---

# 数据

## List

```rust
use fluent_components::{List, ListGroup, ListItem, ListSelectionMode};

List::new("tasks")
    .selection_mode(ListSelectionMode::Single)
    .item(ListItem::new("one", "Design tokens").secondary_text("Fluent 2"))
    .item(ListItem::new("two", "Components"))
    .group(
        ListGroup::new("Archive")
            .item(ListItem::new("old", "2024 planning")),
    )
    .on_selection_change(|items, _, _| println!("{items:?}"));
```

- 行高由内容测量（最小 40），`ListItem::height` 可显式覆盖
- 分组标题 32px，不可选，键盘导航跳过
- 整表一个 Tab 停靠点，Up/Down/Home/End 移动活动行并自动滚入视口

## Table / DataGrid

```rust
use fluent_components::{Table, TableColumn, TableRow, TableSelectionMode};

Table::new("people")
    .selection_mode(TableSelectionMode::Multiple)
    .column(TableColumn::new("name", "Name").sortable(true))
    .column(TableColumn::new("role", "Role"))
    .row(
        TableRow::new("ada")
            .cell("Ada Lovelace")
            .cell("Mathematician"),
    )
    .row(
        TableRow::new("grace")
            .cell("Grace Hopper")
            .cell("Rear Admiral"),
    )
    .on_sort_change(|sort, _, _| println!("{sort:?}"));
```

- small 32 / medium 44 行高
- 多选 16px 复选框（全选/半选），选中行 3px 品牌条
- `resizableColumns` 拖拽列右缘调整宽度（最小 48px）
- `reorderableColumns` 拖拽表头重排；重排不会触发排序
- `DataGrid` 是 `Table` 的别名

## Overflow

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

## Carousel

```rust
use fluent_components::{
    Carousel, CarouselAlign, CarouselCard, CarouselGroupSize, CarouselMotion,
};

Carousel::new("gallery")
    .group_size(CarouselGroupSize::Auto)
    .align(CarouselAlign::Center)
    .circular(true)
    .draggable(true)
    .motion(CarouselMotion::Slide)
    .card(CarouselCard::new().child("Slide 1"))
    .card(CarouselCard::new().child("Slide 2"));
```

- slide 弹簧平移；fade 300ms 交叉淡入
- 页码 tablist：左右键移焦点、Home/End、Enter/Space 跳页
- `groupSize=auto` 按视口宽度与卡片自然宽度计算每页数量
- 拖拽释放按最近 120ms 速度做惯性投影

## MenuGrid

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
