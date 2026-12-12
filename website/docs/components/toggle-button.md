---
title: ToggleButton
description: 带 checked 状态的切换按钮。
---

# ToggleButton

<WasmDemo component="toggle-button" />

带 checked 状态的切换按钮。

```rust
use fluent_components::ToggleButton;

ToggleButton::new("bold")
    .label("Bold")
    .checked(true)
    .on_click(|_, _, _| {});
```

`checked` 使用 Fluent selected 配色；`is_accessible(true)` 改为品牌实心以保证对比度。
