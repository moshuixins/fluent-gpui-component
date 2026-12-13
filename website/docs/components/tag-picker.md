---
title: TagPicker
description: TagPicker 用 Tag 显示已选项，适合选多个人或标签。
---

# TagPicker

TagPicker 用 Tag 显示已选项，适合选多个人或标签。

<WasmDemo component="tag-picker" />

## 用法

```rust
use fluent_components::{TagPicker, TagPickerSelectionMode};

TagPicker::new("people")
    .option("ada", "Ada Lovelace")
    .option("grace", "Grace Hopper")
    .selection_mode(TagPickerSelectionMode::Multiselect);
```

选中项以 Tag 排在输入框内；输入过滤由 `on_change` 驱动。
