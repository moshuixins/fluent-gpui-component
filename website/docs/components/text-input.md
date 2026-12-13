---
title: TextInput
description: TextInput 是单行文本输入框，外观与 Fluent Input 一致。
---

# TextInput

TextInput 是单行文本输入框，外观与 Fluent Input 一致。

<WasmDemo component="text-input" />

## 用法

输入框由 `InputState`（gpui-base）与 `TextInput` 组件 entity 组成：

```rust
use fluent_base::InputState;
use fluent_components::TextInput;
use gpui::{App, AppContext, Window};

let state = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
let input = cx.new(|cx| TextInput::new("name", state, cx).invalid(false));
```

在 `Render` 中直接渲染 entity：

```rust
input.clone()
```

支持 `appearance`（outline / underline / filled-darker / filled-lighter）、`size`、`disabled`、`invalid`、`contentBefore` / `contentAfter`、`type`（text / email / password / number / search / tel / url）。

密码使用 gpui-base masked 字符；搜索框会自动出现 Search 图标与清除按钮。
