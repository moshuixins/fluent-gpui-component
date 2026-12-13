---
title: ToggleButton
description: ToggleButton 是带选中状态的按钮，按一下保持选中，再按一下取消。
---

# ToggleButton

ToggleButton 是带选中状态的按钮，按一下保持选中，再按一下取消。

<WasmDemo component="toggle-button" />

## 用法

```rust
use fluent_components::ToggleButton;

ToggleButton::new("bold")
    .label("Bold")
    .checked(true)
    .on_click(|_, _, _| {});
```

`checked` 使用 Fluent selected 配色；`is_accessible(true)` 改为品牌实心以保证对比度。
