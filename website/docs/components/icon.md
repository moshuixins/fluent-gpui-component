---
title: Icon
description: Icon 显示 Fluent System Icons 中的图标，可以按尺寸、线框/实心和颜色选择资源。
---

# Icon

Icon 显示 Fluent System Icons 中的图标，可以按尺寸、线框/实心和颜色选择资源。

<WasmDemo component="icon" />

## 用法

```rust
use fluent_components::{Icon, IconName, IconStyle};

Icon::new(IconName::Checkmark).size(16.0);
Icon::new(IconName::Calendar).style(IconStyle::Color);
```

完整 Fluent System Icons；未引用图标由链接器自动裁剪。详见[图标指南](../guide/icons)。
