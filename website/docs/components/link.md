---
title: Link
description: Fluent 链接。
---

# Link

<WasmDemo component="link" />

Fluent 链接。

```rust
use fluent_components::Link;

Link::new("docs", "Fluent 2")
    .href("https://fluent2.microsoft.design/")
    .appearance(LinkAppearance::Default);
```

`inline(true)` 用于正文内联链接。
