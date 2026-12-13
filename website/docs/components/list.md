---
title: List
description: List 是列表，可以带副文本、分组和不同行高。
---

# List

List 是列表，可以带副文本、分组和不同行高。

<WasmDemo component="list" />

## 用法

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
