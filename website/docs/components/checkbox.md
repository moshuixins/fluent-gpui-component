---
title: Checkbox
description: Checkbox 是复选框，有未选、已选和半选三种状态。
---

# Checkbox

Checkbox 是复选框，有未选、已选和半选三种状态。

<WasmDemo component="checkbox" />

## 用法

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
