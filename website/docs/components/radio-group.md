---
title: RadioGroup
description: RadioGroup 把一组 Radio 放在一起，保证同时只选中一个。
---

# RadioGroup

RadioGroup 把一组 Radio 放在一起，保证同时只选中一个。

<WasmDemo component="radio-group" />

::: info 相关
示例里也用到 Radio。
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
