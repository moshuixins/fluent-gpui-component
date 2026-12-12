---
title: Persona
description: 头像 + 多行文本。
---

# Persona

<WasmDemo component="persona" />

头像 + 多行文本。

```rust
use fluent_components::Persona;

Persona::new()
    .avatar(avatar)
    .primary_text("Ada Lovelace")
    .secondary_text("Mathematician")
    .tertiary_text("London");
```
