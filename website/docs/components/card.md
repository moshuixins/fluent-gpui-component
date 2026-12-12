---
title: Card / CardHeader / CardPreview / CardFooter
description: 卡片与三列 CardHeader。
---

# Card / CardHeader / CardPreview / CardFooter

<WasmDemo component="card" />

卡片与三列 CardHeader。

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
