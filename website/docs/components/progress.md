---
title: Progress
description: Progress 是进度条，可以显示确定进度，也可以显示不确定进度。
---

# Progress

Progress 是进度条，可以显示确定进度，也可以显示不确定进度。

<WasmDemo component="progress" />

::: info 相关
示例里也用到 Spinner、Skeleton。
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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Progress

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `value: f32` | 确定进度。数值按 0..=1 理解，可用 Self::max 改成别的量程。 |
| `indeterminate` | — | 不确定进度：一条 33% 宽的条循环滑过。 |
| `value` | `value: f32` | 设置当前进度值。 |
| `max` | `max: f32` | 设置最大数量。 |
| `thickness` | `thickness: ProgressThickness` | 设置进度条粗细。 |
| `shape` | `shape: ProgressShape` | 设置形状。 |
| `color` | `color: ProgressColor` | 设置颜色。 |

### 参数

#### ProgressThickness

厚度。对应 Fluent 的 thickness。

| 取值 | 说明 |
|---|---|
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### ProgressShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Rounded`（默认） | 圆角。 |
| `Square` | 方角。 |

#### ProgressColor

状态色。对应 Fluent 的 color。

| 取值 | 说明 |
|---|---|
| `Brand`（默认） | 品牌色。 |
| `Success` | 成功色。 |
| `Warning` | 警告色。 |
| `Error` | 错误色。 |
