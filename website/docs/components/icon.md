---
title: Icon
description: Fluent System Icons。
---

# Icon

<WasmDemo component="icon" />

Fluent System Icons。

```rust
use fluent_components::{Icon, IconName, IconStyle};

Icon::new(IconName::Checkmark).size(16.0);
Icon::new(IconName::Calendar).style(IconStyle::Color);
```

完整 Fluent System Icons；未引用图标由链接器自动裁剪。详见[图标指南](../guide/icons)。
