---
title: Radio
description: Radio 是单选按钮，通常放在 RadioGroup 里使用。
---

# Radio

Radio 是单选按钮，通常放在 RadioGroup 里使用。

<WasmDemo component="radio" />

::: info 相关
示例里也用到 RadioGroup。
:::

## 用法

```rust
use fluent_components::{Radio, RadioGroup};

RadioGroup::new("plan")
    .value("pro")
    .on_change(|value, _| println!("{value}"))
    .child(Radio::new("free").value("free").label("Free"))
    .child(Radio::new("pro").value("pro").label("Pro"));
```

RadioGroup 是单一 Tab 停靠点，方向键循环，Space 选择。
