---
title: TagPicker
description: 以 Tag 展示选中项的选择器。
---

# TagPicker

<WasmDemo component="tag-picker" />

以 Tag 展示选中项的选择器。

```rust
use fluent_components::{TagPicker, TagPickerSelectionMode};

TagPicker::new("people")
    .option("ada", "Ada Lovelace")
    .option("grace", "Grace Hopper")
    .selection_mode(TagPickerSelectionMode::Multiselect);
```

选中项以 Tag 排在输入框内；输入过滤由 `on_change` 驱动。
