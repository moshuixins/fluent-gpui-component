---
title: Spinner
description: Spinner 是加载动画，可以带标签。
---

# Spinner

Spinner 是加载动画，可以带标签。

<WasmDemo component="spinner" />

::: info 相关
示例里也用到 Progress、Skeleton。
:::

## 用法

```rust
use fluent_components::{
    Progress, ProgressColor, ProgressShape, ProgressThickness,
    Skeleton, SkeletonShape, Spinner, SpinnerSize, SpinnerLabelPosition,
};

Progress::new(64.0)
    .max(100.0)
    .thickness(ProgressThickness::Medium)
    .shape(ProgressShape::Rounded)
    .color(ProgressColor::Brand);

Spinner::new()
    .size(SpinnerSize::Medium)
    .label("Loading")
    .label_position(SpinnerLabelPosition::Below);

Skeleton::new()
    .shape(SkeletonShape::Rounded)
    .size(12.0);
```

Progress indeterminate 3s 滑动；Spinner 1.5s 旋转 + 弧长往返；Skeleton wave 3s / pulse 1s。
