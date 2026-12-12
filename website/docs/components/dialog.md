---
title: Dialog
description: 模态对话框。
---

# Dialog

<WasmDemo component="dialog" />

模态对话框。

::: info 相关
本页代码片段也包含 AlertDialog 的用法。
:::

```rust
use fluent_components::{Dialog, AlertDialog, Button};

Dialog::new("rename")
    .open(open)
    .title("Rename file")
    .body(Text::new("Enter a new name."))
    .action(Button::new("cancel").label("Cancel"))
    .action(Button::new("save").label("Save").primary())
    .on_close(|_, _, cx| { /* 写回 open=false */ });
```

- 8px 圆角、shadow64、24px padding、maxWidth 600
- 焦点陷阱、Esc/遮罩关闭；250ms 淡入/淡出
- 无 transform：0.85→1 缩放不可实现
- AlertDialog 使用同一面板与模态行为，语义更严格
