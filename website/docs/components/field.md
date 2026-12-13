---
title: Field
description: Field 把标签、提示和校验消息包在输入控件外面。
---

# Field

Field 把标签、提示和校验消息包在输入控件外面。

<WasmDemo component="field" />

::: info 相关
示例里也用到 Label。
:::

## 用法

```rust
use fluent_components::{Field, Label, LabelSize};

Field::new()
    .label("Display name")
    .hint("Shown to other people")
    .child(input);

Label::new("Email").size(LabelSize::Large).required(true);
```

Field 横向布局为 33% / 1fr；校验消息带 12px 状态图标。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Field

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Field。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `required` | `required: bool` | 标记为必填。 |
| `size` | `size: FieldSize` | 设置尺寸。 |
| `validation_state` | `state: ValidationState` | 设置校验状态。 |
| `validation_message` | `message: impl Into<SharedString>` | 设置校验消息。 |
| `hint` | `hint: impl Into<SharedString>` | 设置提示文本。 |
| `orientation` | `orientation: FieldOrientation` | 设置方向。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |

### 参数

#### FieldSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### ValidationState

校验状态。对应 Fluent 的 validationState。

| 取值 | 说明 |
|---|---|
| `None`（默认） | 不做校验。 |
| `Error` | 错误色。 |
| `Warning` | 警告色。 |
| `Success` | 成功色。 |

#### FieldOrientation

排布方向。对应 Fluent 的 orientation。

| 取值 | 说明 |
|---|---|
| `Vertical`（默认） | 纵向排列。 |
| `Horizontal` | 横向排列。 |
