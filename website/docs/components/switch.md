---
title: Switch
description: 开关。
---

# Switch

<WasmDemo component="switch" />

开关。

```rust
use fluent_components::{Switch, SwitchSize};

Switch::new("wifi")
    .label("Wi-Fi")
    .checked(true)
    .size(SwitchSize::Medium)
    .on_change(|on, _| println!("{on}"));
```

尺寸 small 32×16 / medium 40×20；thumb 200ms spring 过渡。
