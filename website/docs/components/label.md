---
title: Label
description: Label 是表单字段的标签，可以标出必填。
---

# Label

Label 是表单字段的标签，可以标出必填。

<WasmDemo component="label" />

::: info 相关
示例里也用到 Field。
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

#### Label

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `text: impl Into<SharedString>` | 创建 Label。 |
| `required` | `required: bool` | 必填：在文字后追加红色 *。 |
| `required_text` | `marker: impl Into<SharedString>` | 自定义必填标记文本(Fluent 允许 required 是字符串)。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `size` | `size: LabelSize` | 设置尺寸。 |
| `weight` | `weight: LabelWeight` | 设置字重。 |

### 参数

#### LabelSize

标签尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### LabelWeight

字重。对应 Fluent 的 weight。

| 取值 | 说明 |
|---|---|
| `Regular`（默认） | 常规字重。 |
| `Semibold` | 半粗体。 |
