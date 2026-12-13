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
