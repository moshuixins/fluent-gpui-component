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
