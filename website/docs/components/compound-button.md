---
title: CompoundButton
description: 双行文本按钮。
---

# CompoundButton

<WasmDemo component="compound-button" />

双行文本按钮。

双行按钮，主文字 + 第二行说明：

```rust
use fluent_components::CompoundButton;

CompoundButton::new("export")
    .label("Export")
    .secondary_content("Download as CSV")
    .icon(Icon::new(IconName::ArrowRight));
```
