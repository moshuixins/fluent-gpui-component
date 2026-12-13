---
title: Nav
description: Nav 是侧边导航，支持分组、展开和选中状态。
---

# Nav

Nav 是侧边导航，支持分组、展开和选中状态。

<WasmDemo component="nav" />

## 用法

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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Nav

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Nav。 |
| `item` | `item: NavItem` | 添加一项。 |
| `category` | `category: NavCategory` | 添加分类。 |
| `section` | `title: impl Into<SharedString>` | 添加分区。 |
| `divider` | — | 添加分隔线。 |
| `selected_value` | `value: impl Into<SharedString>` | 设置受控选中值。 |
| `default_selected_value` | `value: impl Into<SharedString>` | 设置初始选中值。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `max_items` | `max_items: usize` | 最多渲染多少个根级条目，其余进入 "More" 菜单。 |
| `collapse_width` | `width: f32` | 当导航宽度小于该值时，只保留 narrow_max_items 个条目，其余进入 "More" 菜单；宽度恢复后自动展开。 |
| `narrow_max_items` | `max_items: usize` | 窄容器下保留的根级条目数(默认 3)。 |
| `tabbable` | `tabbable: bool` | 是否让每一项都进入 Tab 序。Fluent 默认 false(单一 Tab 停靠点 + 方向键导航)；设为 true 时可用 Tab 逐项访问。 |
| `on_select` | `handler: impl Fn(&SharedString, &mut Window, &mut App)` | 选中回调。 |

#### NavItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `value: impl Into<SharedString>`<br>`text: impl Into<SharedString>` | 创建 NavItem。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `badge` | `badge: impl IntoElement` | 项尾的徽标/计数。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `href` | `href: impl Into<SharedString>` | 设置链接地址。 |

#### NavCategory

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `value: impl Into<SharedString>`<br>`text: impl Into<SharedString>` | 创建 NavCategory。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `badge` | `badge: impl IntoElement` | 设置角标。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `default_expanded` | `expanded: bool` | 设置初始是否展开。 |
| `item` | `item: NavItem` | 添加一项。 |
| `items` | `items: impl IntoIterator<Item = NavItem>` | 批量添加项。 |
