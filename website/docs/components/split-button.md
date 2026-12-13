---
title: SplitButton
description: SplitButton 把主动作和菜单分成两段：左边执行默认操作，右边展开更多操作。
---

# SplitButton

SplitButton 把主动作和菜单分成两段：左边执行默认操作，右边展开更多操作。

<WasmDemo component="split-button" />

## 用法

```rust
use fluent_components::SplitButton;

SplitButton::new("run")
    .label("Run")
    .primary()
    .on_click(|_, _, _| {});
```

主段与菜单段共享圆角，中缝 1px 分隔线；菜单段最小宽 24/32/40。
