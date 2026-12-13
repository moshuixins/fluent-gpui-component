---
title: Combobox
description: Combobox 把输入框和选项列表放在一起。输入文字可以过滤选项，也可以直接提交自由文本。
---

# Combobox

Combobox 把输入框和选项列表放在一起。输入文字可以过滤选项，也可以直接提交自由文本。

<WasmDemo component="combobox" />

## 用法

可编辑输入 + Listbox：

```rust
use fluent_components::Combobox;

Combobox::new("city")
    .option("seattle", "Seattle")
    .option("shanghai", "Shanghai")
    .on_change(|text, _, _| { /* 由调用方过滤 */ });
```

`multiselect`、`freeform`、`clearable`；Down/Up 移动、Enter 提交、Esc 恢复输入。
