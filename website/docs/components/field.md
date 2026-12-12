---
title: Field
description: 标签、提示与校验消息的表单容器。
---

# Field

<WasmDemo component="field" />

标签、提示与校验消息的表单容器。

::: info 相关
本页代码片段也包含 Label 的用法。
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
