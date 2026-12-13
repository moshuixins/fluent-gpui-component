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
