---
title: 输入
description: TextInput、Textarea、NumberInput、SearchBox、OtpInput、ColorPicker、Field、Label 与 Link。
---

# 输入

## TextInput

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

## SearchBox

```rust
let search = cx.new(|cx| SearchBox::new("search", state, cx));
```

最大宽 468；值非空时显示清除按钮。

## Textarea

```rust
use fluent_base::TextareaState;
use fluent_components::Textarea;

let state = cx.new(|cx| TextareaState::new(window, cx));
let area = cx.new(|cx| Textarea::new("notes", state, cx));
```

size 40/52/64，min/maxHeight 200/260/320。

## NumberInput

```rust
use fluent_components::NumberInput;

let state = cx.new(|cx| InputState::new(window, cx).default_value("42"));
let number = cx.new(|cx| NumberInput::new("count", state, cx));
```

右侧 24px 步进列；Up/Down、PageUp/Down 与长按步进。`SpinButton` 是 `NumberInput` 的别名。

## OtpInput

```rust
use fluent_base::OtpState;
use fluent_components::OtpInput;

let otp = cx.new(|cx| OtpState::new(6, window, cx));
OtpInput::new("code", otp);
```

Fluent v9 没有 OtpInput，本组件按通用输入框规则自定：40×48、当前格 2px 品牌描边。

## ColorPicker / SwatchPicker

```rust
use fluent_components::{ColorPicker, ColorSwatch, SwatchPicker};
use gpui::hsla;

ColorPicker::new("accent").default_value(hsla(0.58, 0.7, 0.45, 1.0));
ColorSwatch::new("red", hsla(0.0, 0.8, 0.5, 1.0)).selected(true);
SwatchPicker::new("palette")
    .colors([hsla(0.0, 0.8, 0.5, 1.0), hsla(0.6, 0.8, 0.5, 1.0)])
    .selected(hsla(0.6, 0.8, 0.5, 1.0));
```

`ColorPicker` 复用 gpui-base ColorPickerState；弹层复用 Popover。

## Label / Field

```rust
use fluent_components::{Field, Label, LabelSize};

Field::new()
    .label("Display name")
    .hint("Shown to other people")
    .child(input);

Label::new("Email").size(LabelSize::Large).required(true);
```

Field 横向布局为 33% / 1fr；校验消息带 12px 状态图标。

## Link

```rust
use fluent_components::Link;

Link::new("docs", "Fluent 2")
    .href("https://fluent2.microsoft.design/")
    .appearance(LinkAppearance::Default);
```

`inline(true)` 用于正文内联链接。
