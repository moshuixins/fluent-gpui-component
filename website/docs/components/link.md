---
title: Link
description: Link 是文本链接，可以带下划线，也可以做成轻量样式。
---

# Link

Link 是文本链接，可以带下划线，也可以做成轻量样式。

<WasmDemo component="link" />

## 用法

```rust
use fluent_components::Link;

Link::new("docs", "Fluent 2")
    .href("https://fluent2.microsoft.design/")
    .appearance(LinkAppearance::Default);
```

`inline(true)` 用于正文内联链接。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Link

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>`<br>`text: impl Into<SharedString>` | 创建 Link。 |
| `href` | `href: impl Into<SharedString>` | 导航目标；没有自定义 on_activate 时用系统浏览器打开。 |
| `appearance` | `appearance: LinkAppearance` | 设置外观。 |
| `inline` | — | 行内链接：不设置字号，继承父文本。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_activate` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 自定义激活行为(替代默认打开 href)。 |

### 参数

#### LinkAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Default`（默认） | 默认样式。 |
| `Subtle` | 低强调样式。 |
