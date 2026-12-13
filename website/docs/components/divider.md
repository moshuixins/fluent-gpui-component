---
title: Divider
description: Divider 是分隔线，可以在中间放一段文字。
---

# Divider

Divider 是分隔线，可以在中间放一段文字。

<WasmDemo component="divider" />

## 用法

```rust
use fluent_components::{Divider, DividerAlignContent};

Divider::new();
Divider::new().content(Text::new("Section"));
Divider::new().content(Text::new("End")).align_content(DividerAlignContent::End);
```

横向 1px；纵向带内容时 minHeight 84，上下 inset 12px。
