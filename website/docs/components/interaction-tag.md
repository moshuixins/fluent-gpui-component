---
title: InteractionTag
description: InteractionTag 是可以点击或关闭的标签。
---

# InteractionTag

InteractionTag 是可以点击或关闭的标签。

<WasmDemo component="interaction-tag" />

::: info 相关
示例里也用到 Tag、TagGroup。
:::

## 用法

```rust
use fluent_components::{
    InteractionTag, Tag, TagAppearance, TagGroup, TagSize, InteractionTagAppearance,
};

Tag::new("design", "Design").appearance(TagAppearance::Brand).size(TagSize::Medium);
InteractionTag::new("filter", "Filter")
    .appearance(InteractionTagAppearance::Outline)
    .dismissible(true);
TagGroup::new("tags").child(tag);
```

Tag 的关闭按钮可聚焦；InteractionTag 主区域与关闭段独立 hover/pressed。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### InteractionTag

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`primary_text: impl Into<SharedString>` | 创建 InteractionTag。 |
| `appearance` | `appearance: InteractionTagAppearance` | 设置外观。 |
| `size` | `size: InteractionTagSize` | 设置尺寸。 |
| `shape` | `shape: InteractionTagShape` | 设置形状。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `secondary_text` | `text: impl Into<SharedString>` | 设置副文本。 |
| `selected` | `selected: bool` | 设置选中项。 |
| `dismissible` | `dismissible: bool` | 允许关闭。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |
| `on_dismiss` | `handler: impl Fn(&mut Window, &mut App)` | 关闭回调。 |

### 参数

#### InteractionTagAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Filled`（默认） | 实心填充。 |
| `Outline` | 描边样式。 |
| `Brand` | 品牌色。 |

#### InteractionTagSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `ExtraSmall` | 更小尺寸。 |
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |

#### InteractionTagShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Rounded`（默认） | 圆角。 |
| `Circular` | 圆形。 |
