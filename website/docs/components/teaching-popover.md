---
title: TeachingPopover
description: 分步教学浮层。
---

# TeachingPopover

<WasmDemo component="teaching-popover" />

分步教学浮层。

```rust
use fluent_components::{TeachingPopover, TeachingStep};

TeachingPopover::new("tour")
    .target(Button::new("start").label("Start tour"))
    .step(TeachingStep::new("Welcome", Text::new("Step one")))
    .step(TeachingStep::new("Next", Text::new("Step two")))
    .on_finish(|_, _| {});
```

步骤切换/首次打开时内容区 200ms 淡入；Back/Next/Finish、Esc/外部关闭。
