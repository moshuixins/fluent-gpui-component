---
title: Divider
description: Divider 是分隔线，可以在中间放一段文字。
---

# Divider

Divider 是分隔线，可以在中间放一段文字。

<WasmDemo component="divider" />

## 用法

```rust
use fluent_components::{Divider, DividerAlignContent};

Divider::new();
Divider::new().content(Text::new("Section"));
Divider::new().content(Text::new("End")).align_content(DividerAlignContent::End);
```

横向 1px；纵向带内容时 minHeight 84，上下 inset 12px。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Divider

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 Divider。 |
| `appearance` | `appearance: DividerAppearance` | 设置外观。 |
| `vertical` | — | 使用纵向分隔线。 |
| `horizontal` | — | 使用横向布局。 |
| `align_content` | `align: DividerAlignContent` | 内容对齐。Fluent 的 alignContent,仅在有内容时生效。 |
| `inset` | — | 两端内缩。Fluent 的 inset。 |
| `content` | `content: impl IntoElement` | 中间嵌入内容(文字、按钮等),线会被打断成两段。 |

### 参数

#### DividerAppearance

强调程度。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Default`（默认） | 默认样式。 |
| `Strong` | 加强样式。 |
| `Brand` | 品牌色。 |
| `Subtle` | 低强调样式。 |

#### Orientation

方向。对应 Fluent 的 orientation。

| 取值 | 说明 |
|---|---|
| `Horizontal`（默认） | 横向排列。 |
| `Vertical` | 纵向排列。 |

#### DividerAlignContent

带内容时的对齐方式。对应 Fluent 的 alignContent。

| 取值 | 说明 |
|---|---|
| `Start` | 内容靠近起点：起点侧只留 8px 短线。 |
| `Center`（默认） | 两侧平分(默认)。 |
| `End` | 内容靠近终点：终点侧只留 8px 短线。 |
