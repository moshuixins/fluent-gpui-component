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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### MessageBar

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 MessageBar。 |
| `intent` | `intent: MessageBarIntent` | 设置消息意图。 |
| `layout` | `layout: MessageBarLayout` | 设置布局。 |
| `shape` | `shape: MessageBarShape` | 设置形状。 |
| `title` | `title: impl Into<SharedString>` | 设置标题。 |
| `message` | `message: impl Into<SharedString>` | 纯文本正文。 |
| `content` | `content: impl IntoElement` | 自定义正文(优先于 message)。 |
| `action` | `action: impl IntoElement` | 追加一个操作元素(按钮/链接等)。 |
| `actions` | `actions: I`<br>`I: IntoIterator<Item = E>` | 多个操作元素(actions 槽)。 |
| `dismissible` | `dismissible: bool` | 允许关闭。 |
| `on_dismiss` | `handler: impl Fn(&mut Window, &mut App)` | 关闭回调。 |

### 参数

#### MessageBarIntent

语义。对应 Fluent 的 intent。

| 取值 | 说明 |
|---|---|
| `Info`（默认） | 信息色。 |
| `Success` | 成功色。 |
| `Warning` | 警告色。 |
| `Error` | 错误色。 |

#### MessageBarLayout

布局。对应 Fluent 的 layout。

| 取值 | 说明 |
|---|---|
| `Singleline`（默认） | 单行布局。 |
| `Multiline` | 多行布局。 |

#### MessageBarShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Rounded`（默认） | 圆角。 |
| `Square` | 方角。 |
