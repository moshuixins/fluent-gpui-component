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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Skeleton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Skeleton。 |
| `animation` | `animation: SkeletonAnimation` | 设置加载动画。 |
| `appearance` | `appearance: SkeletonAppearance` | 设置外观。 |
| `shape` | `shape: SkeletonShape` | 设置形状。 |
| `size` | `size: f32` | rectangle 下是高度;square / circle 下是边长。  Fluent 推荐的取值：8 / 12 / 14 / 16 / 20 / 22 / 24 / 28 / 32 / 36 / 40 / 48 / 52 / 56 / 64 / 72 / 92 / 96 / 120 / 128。 |

### 参数

#### SkeletonAnimation

动画。对应 Fluent 的 animation。

| 取值 | 说明 |
|---|---|
| `Wave`（默认） | 高光带横向扫过(3s,循环)。 |
| `Pulse` | 透明度 1 → 0.4 → 1(1s,循环)。 |

#### SkeletonAppearance

填充外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Opaque`（默认） | 不透明。 |
| `Translucent` | 半透明。 |

#### SkeletonShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Rectangle`（默认） | 宽 100%,高 size,4px 圆角。 |
| `Square` | 方角。 |
| `Circle` | 圆形。 |
