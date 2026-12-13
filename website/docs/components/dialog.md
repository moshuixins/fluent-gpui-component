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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Dialog

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Dialog。 |
| `open` | `open: bool` | 设置对话框的受控开合状态。 |
| `title` | `title: impl Into<SharedString>` | 设置标题。 |
| `description` | `description: impl Into<SharedString>` | 设置描述。 |
| `body` | `body: impl IntoElement` | 标题与描述之外的内容(表单、列表等)。 |
| `action` | `action: impl IntoElement` | 底部操作按钮，按加入顺序从右往左排列。 |
| `on_close` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | Esc、遮罩点击或关闭按钮触发时调用。 |
