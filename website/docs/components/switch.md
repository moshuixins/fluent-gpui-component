---
title: Switch
description: Switch 是开关，用来切换一个立即生效的选项。
---

# Switch

Switch 是开关，用来切换一个立即生效的选项。

<WasmDemo component="switch" />

## 用法

```rust
use fluent_components::{Switch, SwitchSize};

Switch::new("wifi")
    .label("Wi-Fi")
    .checked(true)
    .size(SwitchSize::Medium)
    .on_change(|on, _| println!("{on}"));
```

尺寸 small 32×16 / medium 40×20；thumb 200ms spring 过渡。
