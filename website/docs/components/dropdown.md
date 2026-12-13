---
title: Dropdown
description: Dropdown 是下拉选择，支持多选、清除和分组。
---

# Dropdown

Dropdown 是下拉选择，支持多选、清除和分组。

<WasmDemo component="dropdown" />

## 用法

```rust
use fluent_components::Dropdown;

Dropdown::new("tags")
    .option("design", "Design")
    .option("code", "Code")
    .multiselect(true)
    .clearable(true);
```

单选提交后关闭；多选保持展开；分组使用 `OptionGroup` / `Divider`。
