---
title: Divider
description: 分隔线。
---

# Divider

<WasmDemo component="divider" />

分隔线。

```rust
use fluent_components::{Divider, DividerAlignContent};

Divider::new();
Divider::new().content(Text::new("Section"));
Divider::new().content(Text::new("End")).align_content(DividerAlignContent::End);
```

横向 1px；纵向带内容时 minHeight 84，上下 inset 12px。
