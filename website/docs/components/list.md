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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### List

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 List。 |
| `item` | `item: ListItem` | 添加一项。 |
| `items` | `items: impl IntoIterator<Item = ListItem>` | 批量添加项。 |
| `group` | `group: ListGroup` | 追加一个分组(标题 + 子项)。 |
| `selection_mode` | `mode: ListSelectionMode` | 设置选择模式。 |
| `selected_items` | `items: I`<br>`I: IntoIterator<Item = S>` | 设置受控选中项。 |
| `default_selected_items` | `items: I`<br>`I: IntoIterator<Item = S>` | 设置初始选中项。 |
| `height` | `height: f32` | 设置高度。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_selection_change` | `handler: impl Fn(Vec<SharedString>, &mut Window, &mut App)` | 选择变化回调。 |

#### ListItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `value: impl Into<SharedString>`<br>`text: impl Into<SharedString>` | 创建 ListItem。 |
| `secondary_text` | `text: impl Into<SharedString>` | 设置副文本。 |
| `icon` | `icon: impl Into<SharedString>` | 设置图标。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `height` | `height: f32` | 显式行高；不设时由内容自然撑开(最小 40,上下 padding 8)。 |

#### ListGroup

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `header: impl Into<SharedString>` | 创建 ListGroup。 |
| `item` | `item: ListItem` | 添加一项。 |
| `items` | `items: impl IntoIterator<Item = ListItem>` | 批量添加项。 |
| `group` | `group: ListGroup` | 追加一个分组(标题 + 子项)。 |

### 参数

#### ListSelectionMode

选中模式。对应 Fluent 的 selectionMode。

| 取值 | 说明 |
|---|---|
| `Single`（默认） | 单选。 |
| `Multiselect` | 多选。 |
| `None` | 不可选择。 |
