---
title: Text
description: Text 按 Fluent 的字阶显示文本。
---

# Text

Text 按 Fluent 的字阶显示文本。

<WasmDemo component="text" />

## 用法

```rust
use fluent_components::{Text, TextAlign, TextFont, TextSize, TextWeight};

Text::new("Display")
    .size(TextSize::S600)
    .weight(TextWeight::Semibold);

Text::new("1234567890").font(TextFont::Numeric);
Text::new("Body copy").align(TextAlign::Start).wrap(true);
```

字号 100–600 与 Fluent `typographyStyles` 逐档一致；支持 base / monospace / numeric 三种字族。
gpui 没有 text-justify，`align=justify` 退化为 start。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Text

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `content: impl Into<SharedString>` | 创建 Text。 |
| `size` | `size: TextSize` | 设置尺寸。 |
| `weight` | `weight: TextWeight` | 设置字重。 |
| `align` | `align: TextAlign` | 设置对齐方式。 |
| `font` | `font: TextFont` | 设置字体族。 |
| `color` | `color: Hsla` | 覆盖颜色。默认取 colorNeutralForeground1。 |
| `italic` | — | 使用斜体。 |
| `underline` | — | 使用下划线。 |
| `strikethrough` | — | 使用删除线。 |
| `truncate` | — | 超出时截断。 |
| `block` | — | 块级显示。Fluent 的 block。 |
| `wrap` | `wrap: bool` | 是否换行。Fluent 的 wrap,默认 true;false 时 white-space: nowrap。 |

### 参数

#### TextSize

文本字号档位。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `S100` | Fluent 字阶 S100。 |
| `S200` | Fluent 字阶 S200。 |
| `S300`（默认） | Fluent 字阶 S300。 |
| `S400` | Fluent 字阶 S400。 |
| `S500` | Fluent 字阶 S500。 |
| `S600` | Fluent 字阶 S600。 |

#### TextWeight

字重。对应 Fluent 的 weight。

| 取值 | 说明 |
|---|---|
| `Regular`（默认） | 常规字重。 |
| `Medium` | 中尺寸。 |
| `Semibold` | 半粗体。 |
| `Bold` | 粗体。 |

#### TextAlign

对齐方式。对应 Fluent 的 align。

| 取值 | 说明 |
|---|---|
| `Start`（默认） | 位于起始侧。 |
| `Center` | 居中。 |
| `End` | 位于末尾侧。 |
| `Justify` | 两端对齐。 |

#### TextFont

字族。对应 Fluent 的 font。

| 取值 | 说明 |
|---|---|
| `Base`（默认） | 正文字体。 |
| `Monospace` | 等宽字体。 |
| `Numeric` | 数字字体。 |
