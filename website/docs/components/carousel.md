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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Carousel

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Carousel。 |
| `card` | `card: CarouselCard` | 添加卡片。 |
| `cards` | `cards: I`<br>`I: IntoIterator<Item = CarouselCard>` | 批量添加卡片。 |
| `appearance` | `appearance: CarouselAppearance` | 设置外观。 |
| `active_index` | `index: usize` | 设置受控当前页。 |
| `default_active_index` | `index: usize` | 设置初始当前页。 |
| `group_size` | `size: impl Into<CarouselGroupSize>` | 设置每组显示几张卡片。 |
| `align` | `align: CarouselAlign` | 设置对齐方式。 |
| `circular` | `circular: bool` | 使用循环切换。 |
| `draggable` | `draggable: bool` | 允许拖拽翻页。 |
| `whitespace` | `whitespace: bool` | 设置卡片间距。 |
| `motion` | `motion: CarouselMotion` | 设置切换动画。 |
| `gap` | `gap: f32` | 卡片间距;Fluent 由用户在 Slider 上写 gap。 |
| `navigation` | `navigation: bool` | 是否渲染上一页 / 页码 / 下一页控件。 |
| `nav_layout` | `layout: CarouselNavLayout` | 设置导航布局。 |
| `nav_appearance` | `appearance: CarouselNavAppearance` | 设置导航外观。 |
| `autoplay_button` | `show: bool` | 显示自动播放开关。Fluent 中该按钮由用户放到 NavContainer 里。 |
| `autoplay_interval` | `interval: Duration` | 设置自动播放间隔。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_active_index_change` | `handler: impl Fn(usize, &mut Window, &mut App)` | 当前页变化回调。 |
| `on_autoplay_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 自动播放状态变化回调。 |

#### CarouselCard

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 CarouselCard。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |
| `children` | `children: I`<br>`I: IntoIterator<Item = E>` | 批量添加子元素。 |
| `auto_size` | `auto_size: bool` | 卡片宽度跟随内容，而不是平分一页。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |

### 参数

#### CarouselAppearance

容器外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Flat`（默认） | 无阴影的平面卡片。 |
| `Elevated` | 卡片圆角 XLarge + shadow16,轮播四周留出 16px。 |

#### CarouselGroupSize

每页卡片数。对应 Fluent 的 groupSize(数字或 'auto')。

| 取值 | 说明 |
|---|---|
| `Auto`（默认） | 按 auto_size 卡片的自然宽度与 viewport 宽度计算每页数量；没有 auto-size 卡片(卡片平分 viewport)时为 1。 |
| `Fixed` | `usize`；固定数量或宽度。 |

#### CarouselAlign

当前页在不满一页时的对齐方式。

| 取值 | 说明 |
|---|---|
| `Start` | 位于起始侧。 |
| `Center`（默认） | 居中。 |
| `End` | 位于末尾侧。 |

#### CarouselMotion

翻页动效。对应 Fluent 的 motion。

| 取值 | 说明 |
|---|---|
| `Slide`（默认） | 滑动切换。 |
| `Fade` | 淡入淡出。 |

#### CarouselNavLayout

导航控件布局。对应 CarouselNavContainer 的 layout。

| 取值 | 说明 |
|---|---|
| `Inline`（默认） | 控件在 viewport 下方居中。 |
| `InlineWide` | 控件在 viewport 下方，上一页/下一页贴到两侧。 |
| `Overlay` | 控件叠在 viewport 底部居中。 |
| `OverlayWide` | 叠在底部，上一页/下一页贴到两侧。 |
| `OverlayExpanded` | 叠在底部，上一页/下一页在左右垂直居中。 |

#### CarouselNavAppearance

页码指示点外观。对应 CarouselNav 的 appearance。

| 取值 | 说明 |
|---|---|
| `Neutral`（默认） | 中性色。 |
| `Brand` | 品牌色。 |
