---
title: Skeleton
description: Skeleton 是加载占位块，用灰条表示还没加载出来的内容。
---

# Skeleton

Skeleton 是加载占位块，用灰条表示还没加载出来的内容。

<WasmDemo component="skeleton" />

::: info 相关
示例里也用到 Progress、Spinner。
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
