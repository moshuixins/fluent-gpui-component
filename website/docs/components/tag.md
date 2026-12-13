---
title: Tag
description: Tag 是短标签，可以带图标、颜色和关闭按钮。
---

# Tag

Tag 是短标签，可以带图标、颜色和关闭按钮。

<WasmDemo component="tag" />

::: info 相关
示例里也用到 InteractionTag、TagGroup。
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

#### Tag

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`text: impl Into<SharedString>` | 创建 Tag。 |
| `appearance` | `appearance: TagAppearance` | 设置外观。 |
| `size` | `size: TagSize` | 设置尺寸。 |
| `shape` | `shape: TagShape` | 设置形状。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `secondary_text` | `text: impl Into<SharedString>` | 主文字后面的弱化说明。 |
| `dismissible` | `dismissible: bool` | 允许关闭。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_dismiss` | `handler: impl Fn(&mut Window, &mut App)` | 关闭回调。 |

### 参数

#### TagAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Filled`（默认） | 实心填充。 |
| `Outline` | 描边样式。 |
| `Brand` | 品牌色。 |

#### TagSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `ExtraSmall` | 更小尺寸。 |
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |

#### TagShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Rounded`（默认） | 圆角。 |
| `Circular` | 圆形。 |
