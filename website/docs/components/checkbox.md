---
title: Checkbox
description: 三态复选框。
---

# Checkbox

<WasmDemo component="checkbox" />

三态复选框。

```rust
use fluent_components::{Checkbox, Checked, CheckboxSize};
use fluent_base::ControlSize;

Checkbox::new("terms")
    .label("Accept terms")
    .checked(Checked::Checked)
    .size(CheckboxSize::Medium);
```

三态：`Checked::Unchecked` / `Checked::Checked` / `Checked::Mixed`。`Mixed` 显示减号。
`on_change` 接收切换后的 `Checked`。
