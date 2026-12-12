---
title: MessageBar
description: 意图消息条。
---

# MessageBar

<WasmDemo component="message-bar" />

意图消息条。

```rust
use fluent_components::{MessageBar, MessageBarIntent, MessageBarLayout};

MessageBar::new("saved")
    .intent(MessageBarIntent::Success)
    .layout(MessageBarLayout::Singleline)
    .title("Changes saved")
    .dismissible(true);
```

意图使用 status subtle 背景与 Fluent filled 图标；支持正文、操作槽与关闭。
