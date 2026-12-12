---
title: Label
description: 表单标签。
---

# Label

<WasmDemo component="label" />

表单标签。

::: info 相关
本页代码片段也包含 Field 的用法。
:::

```rust
use fluent_components::{Field, Label, LabelSize};

Field::new()
    .label("Display name")
    .hint("Shown to other people")
    .child(input);

Label::new("Email").size(LabelSize::Large).required(true);
```

Field 横向布局为 33% / 1fr；校验消息带 12px 状态图标。
