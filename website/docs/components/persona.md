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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Persona

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Persona。 |
| `avatar` | `avatar: impl IntoElement` | 添加头像。 |
| `name` | `name: impl Into<SharedString>` | 设置名称。 |
| `primary_text` | `text: impl Into<SharedString>` | 设置主文本。 |
| `secondary_text` | `text: impl Into<SharedString>` | 设置副文本。 |
| `tertiary_text` | `text: impl Into<SharedString>` | 设置第三行文本。 |
| `quaternary_text` | `text: impl Into<SharedString>` | 设置第四行文本。 |
| `presence` | `presence: impl IntoElement` | 设置在线状态角标。 |
| `presence_only` | `presence_only: bool` | 只保留头像与 presence。 |
| `text_alignment` | `alignment: PersonaTextAlignment` | 设置文本对齐方式。 |

### 参数

#### PersonaTextAlignment

文本对齐。对应 Fluent 的 textAlignment。

| 取值 | 说明 |
|---|---|
| `Start`（默认） | 位于起始侧。 |
| `Center` | 居中。 |
