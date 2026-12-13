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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Textarea

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`state: Entity<TextareaState>`<br>`cx: &mut gpui::Context<Self>` | 创建 Textarea。 |
| `rows` | `rows: usize` | 显式按行数定高。不设置时用 Fluent 的 minHeight(40/52/64 按尺寸)。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 校验失败态：描边转为危险色。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `appearance` | `appearance: InputAppearance` | outline(默认)/ filled-darker / filled-lighter。  Fluent 的 Textarea 没有 underline；传 Underline 会得到无描边的透明框。 |
