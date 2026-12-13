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
