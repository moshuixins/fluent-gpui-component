---
title: RatingDisplay
description: RatingDisplay 只显示星级和评价人数，不接收点击。
---

# RatingDisplay

RatingDisplay 只显示星级和评价人数，不接收点击。

<WasmDemo component="rating-display" />

::: info 相关
示例里也用到 Rating。
:::

## 用法

```rust
use fluent_components::{Rating, RatingDisplay, RatingSize};

Rating::new("score")
    .value(3.5)
    .step(0.5)
    .size(RatingSize::Medium)
    .on_change(|value, _, _| println!("{value}"));

RatingDisplay::new("average", 4.3).count(128);
```

Rating 使用 canvas 五角星，点击按指针横向位置取整/半星；RatingDisplay 按 value 小数比例裁剪填充。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### RatingDisplay

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`value: f32` | 创建 RatingDisplay。 |
| `max` | `max: usize` | 设置最大数量。 |
| `count` | `count: usize` | 评价数量，例如 (1,234)。 |
| `compact` | `compact: bool` | 只显示一颗星 + 数值。 |
| `size` | `size: RatingSize` | 设置尺寸。 |
| `color` | `color: RatingColor` | 设置颜色。 |

### 参数

#### RatingSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### RatingColor

颜色。对应 Fluent 的 color。

| 取值 | 说明 |
|---|---|
| `Marigold`（默认） | 金盏花色。 |
| `Neutral` | 中性色。 |
| `Brand` | 品牌色。 |
