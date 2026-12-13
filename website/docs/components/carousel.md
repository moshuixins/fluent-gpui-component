---
title: Carousel
description: Carousel 是轮播。可以按页切换，也可以拖动卡片翻页。
---

# Carousel

Carousel 是轮播。可以按页切换，也可以拖动卡片翻页。

<WasmDemo component="carousel" />

## 用法

```rust
use fluent_components::{
    Carousel, CarouselAlign, CarouselCard, CarouselGroupSize, CarouselMotion,
};

Carousel::new("gallery")
    .group_size(CarouselGroupSize::Auto)
    .align(CarouselAlign::Center)
    .circular(true)
    .draggable(true)
    .motion(CarouselMotion::Slide)
    .card(CarouselCard::new().child("Slide 1"))
    .card(CarouselCard::new().child("Slide 2"));
```

- slide 弹簧平移；fade 300ms 交叉淡入
- 页码 tablist：左右键移焦点、Home/End、Enter/Space 跳页
- `groupSize=auto` 按视口宽度与卡片自然宽度计算每页数量
- 拖拽释放按最近 120ms 速度做惯性投影
