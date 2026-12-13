---
title: NumberInput
description: NumberInput 是带加减按钮的数字输入框。
---

# NumberInput

NumberInput 是带加减按钮的数字输入框。

<WasmDemo component="number-input" />

## 用法

```rust
use fluent_components::NumberInput;

let state = cx.new(|cx| InputState::new(window, cx).default_value("42"));
let number = cx.new(|cx| NumberInput::new("count", state, cx));
```

右侧 24px 步进列；Up/Down、PageUp/Down 与长按步进。`SpinButton` 是 `NumberInput` 的别名。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### NumberInput

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`state: Entity<InputState>`<br>`cx: &mut gpui::Context<Self>` | 创建 NumberInput。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 标记为校验失败。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `appearance` | `appearance: InputAppearance` | outline(默认)/ underline / filled-darker / filled-lighter。 |
| `stepper` | `stepper: bool` | 是否显示增减按钮。关闭后仍可用上下键步进。 |
