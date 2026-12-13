---
title: Rating
description: Rating 是可点击的星级评分，支持整星和半星。
---

# Rating

Rating 是可点击的星级评分，支持整星和半星。

<WasmDemo component="rating" />

::: info 相关
示例里也用到 RatingDisplay。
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

#### Rating

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Rating。 |
| `value` | `value: f32` | 设置受控评分。 |
| `default_value` | `value: f32` | 设置初始评分。 |
| `step` | `step: f32` | 取值精度：0.5(半星)或 1(整星，默认),对应 Fluent 的 step。 |
| `max` | `max: usize` | 设置最大数量。 |
| `size` | `size: RatingSize` | 设置尺寸。 |
| `color` | `color: RatingColor` | 设置颜色。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `read_only` | `read_only: bool` | 设置只读。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_change` | `handler: impl Fn(f32, &mut Window, &mut App)` | 值变化回调。 |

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
