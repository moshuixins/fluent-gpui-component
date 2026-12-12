---
title: InteractionTag
description: 可交互标签。
---

# InteractionTag

<WasmDemo component="interaction-tag" />

可交互标签。

::: info 相关
本页代码片段也包含 Tag, TagGroup 的用法。
:::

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
