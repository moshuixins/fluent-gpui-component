---
title: CompoundButton
description: CompoundButton 在按钮里放两行字：主标签在上，补充说明在下。
---

# CompoundButton

CompoundButton 在按钮里放两行字：主标签在上，补充说明在下。

<WasmDemo component="compound-button" />

## 用法

双行按钮，主文字 + 第二行说明：

```rust
use fluent_components::CompoundButton;

CompoundButton::new("export")
    .label("Export")
    .secondary_content("Download as CSV")
    .icon(Icon::new(IconName::ArrowRight));
```
