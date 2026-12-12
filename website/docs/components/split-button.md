---
title: SplitButton
description: 主操作与菜单两段式按钮。
---

# SplitButton

<WasmDemo component="split-button" />

主操作与菜单两段式按钮。

```rust
use fluent_components::SplitButton;

SplitButton::new("run")
    .label("Run")
    .primary()
    .on_click(|_, _, _| {});
```

主段与菜单段共享圆角，中缝 1px 分隔线；菜单段最小宽 24/32/40。
