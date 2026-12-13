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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Spinner

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Spinner。 |
| `size` | `size: SpinnerSize` | 设置尺寸。 |
| `appearance` | `appearance: SpinnerAppearance` | 设置外观。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `label_position` | `position: SpinnerLabelPosition` | 设置标签位置。 |

### 参数

#### SpinnerSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `ExtraTiny` | 最小尺寸。 |
| `Tiny` | 小号尺寸。 |
| `ExtraSmall` | 更小尺寸。 |
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |
| `ExtraLarge` | 更大尺寸。 |
| `Huge` | 超大尺寸。 |

#### SpinnerAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Brand`（默认） | 品牌色。 |
| `Inverted` | 放在品牌色底上使用：轨道与文字转白。 |

#### SpinnerLabelPosition

标签位置。对应 Fluent 的 labelPosition。

| 取值 | 说明 |
|---|---|
| `Above` | 标签在圆环上方。 |
| `After`（默认） | 标签在圆环右侧(默认)。 |
| `Below` | 标签在圆环下方。 |
