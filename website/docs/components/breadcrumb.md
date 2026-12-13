---
title: Breadcrumb
description: Breadcrumb 显示当前页在层级里的位置，窄容器下会把中间的项收进省略菜单。
---

# Breadcrumb

Breadcrumb 显示当前页在层级里的位置，窄容器下会把中间的项收进省略菜单。

<WasmDemo component="breadcrumb" />

## 用法

```rust
use fluent_components::{Breadcrumb, BreadcrumbItem};

Breadcrumb::new("path")
    .item(BreadcrumbItem::new("root", "Home").href("/"))
    .item(BreadcrumbItem::new("lib", "Library"))
    .item(BreadcrumbItem::new("file", "Document").current(true))
    .max_items(4);
```

容器宽度不足或超过 `max_items` 时保留首项 + 末尾项，中间项进入 `…` Popover 菜单；宽度恢复自动展开。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Breadcrumb

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Breadcrumb。 |
| `item` | `item: BreadcrumbItem` | 添加一项。 |
| `size` | `size: BreadcrumbSize` | 设置尺寸。 |
| `divider` | `divider: impl Into<SharedString>` | 添加分隔线。 |
| `max_items` | `max_items: usize` | 最多显示多少个面包屑项(不含 …)。至少保留第一项与最后一项。 |
| `overflow_aria_label` | `label: impl Into<SharedString>` | 省略号按钮的读屏名称。 |

#### BreadcrumbItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`text: impl Into<SharedString>` | 创建 BreadcrumbItem。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `href` | `href: impl Into<SharedString>` | 点击后由系统浏览器打开。 |
| `current` | `current: bool` | 标记为当前项。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |

### 参数

#### BreadcrumbSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |
