---
title: Combobox
description: 可编辑、可过滤的下拉。
---

# Combobox

<WasmDemo component="combobox" />

可编辑、可过滤的下拉。

可编辑输入 + Listbox：

```rust
use fluent_components::Combobox;

Combobox::new("city")
    .option("seattle", "Seattle")
    .option("shanghai", "Shanghai")
    .on_change(|text, _, _| { /* 由调用方过滤 */ });
```

`multiselect`、`freeform`、`clearable`；Down/Up 移动、Enter 提交、Esc 恢复输入。
