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
