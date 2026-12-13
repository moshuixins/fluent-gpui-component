---
title: Dialog
description: Dialog 是模态对话框。打开时会挡住后面的内容，并把焦点留在对话框里。
---

# Dialog

Dialog 是模态对话框。打开时会挡住后面的内容，并把焦点留在对话框里。

<WasmDemo component="dialog" />

::: info 相关
示例里也用到 AlertDialog。
:::

## 用法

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
