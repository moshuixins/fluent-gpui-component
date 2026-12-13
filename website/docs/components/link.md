---
title: Link
description: Link 是文本链接，可以带下划线，也可以做成轻量样式。
---

# Link

Link 是文本链接，可以带下划线，也可以做成轻量样式。

<WasmDemo component="link" />

## 用法

```rust
use fluent_components::Link;

Link::new("docs", "Fluent 2")
    .href("https://fluent2.microsoft.design/")
    .appearance(LinkAppearance::Default);
```

`inline(true)` 用于正文内联链接。
