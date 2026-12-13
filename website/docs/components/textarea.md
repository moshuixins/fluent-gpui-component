---
title: Textarea
description: Textarea 是多行文本输入。
---

# Textarea

Textarea 是多行文本输入。

<WasmDemo component="textarea" />

## 用法

```rust
use fluent_base::TextareaState;
use fluent_components::Textarea;

let state = cx.new(|cx| TextareaState::new(window, cx));
let area = cx.new(|cx| Textarea::new("notes", state, cx));
```

size 40/52/64，min/maxHeight 200/260/320。
