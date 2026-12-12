---
title: Dropdown
description: 支持多选、清除与分组的下拉。
---

# Dropdown

<WasmDemo component="dropdown" />

支持多选、清除与分组的下拉。

```rust
use fluent_components::Dropdown;

Dropdown::new("tags")
    .option("design", "Design")
    .option("code", "Code")
    .multiselect(true)
    .clearable(true);
```

单选提交后关闭；多选保持展开；分组使用 `OptionGroup` / `Divider`。
