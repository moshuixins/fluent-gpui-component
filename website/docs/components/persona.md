---
title: Persona
description: Persona 把头像和多行文字放在一起，用来表示一个人。
---

# Persona

Persona 把头像和多行文字放在一起，用来表示一个人。

<WasmDemo component="persona" />

## 用法

```rust
use fluent_components::Persona;

Persona::new()
    .avatar(avatar)
    .primary_text("Ada Lovelace")
    .secondary_text("Mathematician")
    .tertiary_text("London");
```
