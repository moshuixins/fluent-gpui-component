---
title: Field
description: Field 把标签、提示和校验消息包在输入控件外面。
---

# Field

Field 把标签、提示和校验消息包在输入控件外面。

<WasmDemo component="field" />

::: info 相关
示例里也用到 Label。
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
