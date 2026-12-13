---
title: Label
description: Label 是表单字段的标签，可以标出必填。
---

# Label

Label 是表单字段的标签，可以标出必填。

<WasmDemo component="label" />

::: info 相关
示例里也用到 Field。
:::

## 用法

```rust
use fluent_components::{Field, Label, LabelSize};

Field::new()
    .label("Display name")
    .hint("Shown to other people")
    .child(input);

Label::new("Email").size(LabelSize::Large).required(true);
```

Field 横向布局为 33% / 1fr；校验消息带 12px 状态图标。
