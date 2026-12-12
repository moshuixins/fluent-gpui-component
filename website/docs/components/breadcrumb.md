---
title: Breadcrumb
description: 面包屑与溢出菜单。
---

# Breadcrumb

<WasmDemo component="breadcrumb" />

面包屑与溢出菜单。

```rust
use fluent_components::{Breadcrumb, BreadcrumbItem};

Breadcrumb::new("path")
    .item(BreadcrumbItem::new("root", "Home").href("/"))
    .item(BreadcrumbItem::new("lib", "Library"))
    .item(BreadcrumbItem::new("file", "Document").current(true))
    .max_items(4);
```

容器宽度不足或超过 `max_items` 时保留首项 + 末尾项，中间项进入 `…` Popover 菜单；宽度恢复自动展开。
