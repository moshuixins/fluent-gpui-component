---
title: Text
description: Text 按 Fluent 的字阶显示文本。
---

# Text

Text 按 Fluent 的字阶显示文本。

<WasmDemo component="text" />

## 用法

```rust
use fluent_components::{Text, TextAlign, TextFont, TextSize, TextWeight};

Text::new("Display")
    .size(TextSize::S600)
    .weight(TextWeight::Semibold);

Text::new("1234567890").font(TextFont::Numeric);
Text::new("Body copy").align(TextAlign::Start).wrap(true);
```

字号 100–600 与 Fluent `typographyStyles` 逐档一致；支持 base / monospace / numeric 三种字族。
gpui 没有 text-justify，`align=justify` 退化为 start。
