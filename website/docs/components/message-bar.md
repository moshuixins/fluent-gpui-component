---
title: MessageBar
description: MessageBar 是页面里的消息条，用来提示信息、成功、警告或错误。
---

# MessageBar

MessageBar 是页面里的消息条，用来提示信息、成功、警告或错误。

<WasmDemo component="message-bar" />

## 用法

```rust
use fluent_components::{MessageBar, MessageBarIntent, MessageBarLayout};

MessageBar::new("saved")
    .intent(MessageBarIntent::Success)
    .layout(MessageBarLayout::Singleline)
    .title("Changes saved")
    .dismissible(true);
```

意图使用 status subtle 背景与 Fluent filled 图标；支持正文、操作槽与关闭。
