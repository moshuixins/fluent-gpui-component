---
title: Overflow
description: Overflow 把一行放不下的项收进末尾的更多菜单。
---

# Overflow

Overflow 把一行放不下的项收进末尾的更多菜单。

<WasmDemo component="overflow" />

## 用法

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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Overflow

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Overflow。 |
| `item` | `item: OverflowItem` | 添加一项。 |
| `items` | `items: impl IntoIterator<Item = OverflowItem>` | 批量添加项。 |
| `minimum_visible` | `minimum: usize` | 至少显示几项(默认 1)。 |
| `overflow_axis` | `axis: OverflowAxis` | 溢出方向，默认水平。 |
| `overflow_direction` | `direction: OverflowDirection` | 从尾部还是头部开始溢出，默认 End。 |
| `padding` | `padding: f32` | 测量时预留的空间(如旁边放固定按钮),默认 10。 |
| `measure_gap` | `measure_gap: bool` | 是否把行内固定 gap 计入测量。本组件自带 4px gap,故默认 true。 |
| `has_hidden_items` | `has_hidden_items: bool` | 即使没有溢出也预留「⋯」的空间(对应 hasHiddenItems)。 |
| `handle` | `handle: OverflowHandle` | 绑定命令式重算句柄，调用方保存 OverflowHandle 即可在布局提交后 主动触发 update_overflow()。 |
| `menu_content` | `builder: impl Fn(Vec<OverflowItem>, &mut Window, &mut App) -> AnyElement + 'static` | 自定义「⋯」菜单内容，收到隐藏项列表。对应自定义 overflow 菜单。 |
| `group_label` | `group: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 为 group id 提供菜单分区标题；默认菜单会把隐藏项按 group id 分区。 |
| `grouped_menu_content` | `builder: impl Fn(Vec<OverflowGroup>, &mut Window, &mut App) -> AnyElement + 'static` | 自定义「⋯」菜单，收到按 group_id 聚合后的分组列表。 |
| `on_overflow_change` | `handler: impl Fn(OverflowChange, &mut Window, &mut App)` | 可见项变化时回调;OverflowChange 含 hasOverflow、每项与每组可见性。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |

#### OverflowItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 创建 OverflowItem。 |
| `icon` | `icon: impl Into<SharedString>` | 设置图标。 |
| `group_id` | `group: impl Into<SharedString>` | 所属分组;onOverflowChange.group_visibility 按组汇总可见性。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_click` | `handler: impl Fn(&mut Window, &mut App)` | 点击回调。 |

#### OverflowHandle

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 OverflowHandle。 |
| `update_overflow` | `window: &mut Window`<br>`cx: &mut App` | 重新测量并更新溢出状态。 |

#### OverflowChange

| 方法 | 参数 | 说明 |
|---|---|---|
| `is_visible -> bool` | `id: &str` | 当前项是否可见。 |
| `is_group_visible -> bool` | `id: &str` | 当前分组是否可见。 |

### 类型

#### OverflowGroup

溢出菜单中的一个分组。id/label 来自 OverflowItem::group_id 与 Overflow::group_label；没有 group_id 的项归入 id == None 的无标题组。

| 字段 | 类型 |
|---|---|
| `id` | `Option<SharedString>` |
| `label` | `Option<SharedString>` |
| `items` | `Vec<OverflowItem>` |

#### OverflowChange

onOverflowChange 的状态。item_visibility 按 item 顺序给出是否可见。

| 字段 | 类型 |
|---|---|
| `has_overflow` | `bool` |
| `item_visibility` | `Vec<(SharedString, bool)>` |
| `group_visibility` | `Vec<(SharedString, bool)>` |

### 参数

#### OverflowAxis

溢出方向。对应 overflowAxis。

| 取值 | 说明 |
|---|---|
| `Horizontal`（默认） | 横向排列。 |
| `Vertical` | 纵向排列。 |

#### OverflowDirection

溢出方向：从尾部还是头部移除。对应 overflowDirection。

| 取值 | 说明 |
|---|---|
| `End`（默认） | 默认：保留前 N 项，溢出项在尾部。 |
| `Start` | 保留后 N 项，溢出项在头部，「⋯」在行首。 |
