---
title: Textarea
description: 多行文本输入。
---

# Textarea

<WasmDemo component="textarea" />

多行文本输入。

```rust
use fluent_base::TextareaState;
use fluent_components::Textarea;

let state = cx.new(|cx| TextareaState::new(window, cx));
let area = cx.new(|cx| Textarea::new("notes", state, cx));
```

size 40/52/64，min/maxHeight 200/260/320。
