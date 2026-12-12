---
title: RadioGroup
description: 单选组，方向键循环。
---

# RadioGroup

<WasmDemo component="radio-group" />

单选组，方向键循环。

::: info 相关
本页代码片段也包含 Radio 的用法。
:::

```rust
use fluent_components::{Radio, RadioGroup};

RadioGroup::new("plan")
    .value("pro")
    .on_change(|value, _| println!("{value}"))
    .child(Radio::new("free").value("free").label("Free"))
    .child(Radio::new("pro").value("pro").label("Pro"));
```

RadioGroup 是单一 Tab 停靠点，方向键循环，Space 选择。
