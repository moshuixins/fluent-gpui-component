---
title: NumberInput
description: 带步进按钮的数字输入，SpinButton 为别名。
---

# NumberInput

<WasmDemo component="number-input" />

带步进按钮的数字输入，SpinButton 为别名。

```rust
use fluent_components::NumberInput;

let state = cx.new(|cx| InputState::new(window, cx).default_value("42"));
let number = cx.new(|cx| NumberInput::new("count", state, cx));
```

右侧 24px 步进列；Up/Down、PageUp/Down 与长按步进。`SpinButton` 是 `NumberInput` 的别名。
