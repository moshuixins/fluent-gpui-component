---
title: Card / CardHeader / CardPreview / CardFooter
description: Card 是卡片容器，由 CardHeader、CardPreview 和 CardFooter 三部分组成。
---

# Card / CardHeader / CardPreview / CardFooter

Card 是卡片容器，由 CardHeader、CardPreview 和 CardFooter 三部分组成。

<WasmDemo component="card" />

## 用法

```rust
use fluent_components::{Card, CardHeader, CardPreview, CardFooter, Button};

Card::new()
    .child(
        CardHeader::new()
            .header("Card title")
            .description("Supporting text")
            .action(Button::new("more").label("More")),
    )
    .child(CardPreview::new().child(image))
    .child(CardFooter::new().action(Button::new("open").label("Open")));
```

CardHeader 使用 Fluent 三列语义：图片固定列 + 文字 1fr + action 固定列。
appearance filled / filled-alternative / outline / subtle；floating、selected、horizontal。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Card

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Card。 |
| `appearance` | `appearance: CardAppearance` | 设置外观。 |
| `horizontal` | — | 使用横向布局。 |
| `size` | `size: CardSize` | 设置尺寸。 |
| `floating` | — | 浮起：加一层 shadow16,与静止的卡片区分。 |
| `selected` | `selected: bool` | 选中态(仅对可交互卡片有意义)。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 设置点击回调后卡片进入可交互态：hover 抬升、pressed 换色。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |

#### CardHeader

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 CardHeader。 |
| `image` | `image: impl IntoElement` | 设置头像图片。 |
| `image_size` | `size: f32` | 设置图片区域尺寸。 |
| `header` | `header: impl Into<SharedString>` | 设置头部内容。 |
| `description` | `description: impl Into<SharedString>` | 设置描述。 |
| `action` | `action: impl IntoElement` | 添加一个操作按钮。 |

#### CardPreview

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 CardPreview。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |
| `children` | `children: I`<br>`I: IntoIterator<Item = E>` | 批量添加子元素。 |

#### CardFooter

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 CardFooter。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |
| `children` | `children: I`<br>`I: IntoIterator<Item = E>` | 批量添加子元素。 |
| `action` | `action: impl IntoElement` | 添加一个操作按钮。 |

### 参数

#### CardAppearance

填充方式。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Filled`（默认） | 实心填充。 |
| `FilledAlternative` | NeutralBackground2 底 + shadow4。 |
| `Outline` | 描边样式。 |
| `Subtle` | 低强调样式。 |

#### CardOrientation

排布方向。对应 Fluent 的 orientation。

| 取值 | 说明 |
|---|---|
| `Vertical`（默认） | 纵向排列。 |
| `Horizontal` | 横向排列。 |

#### CardSize

尺寸。对应 Fluent 的 size,决定内边距与圆角。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |
