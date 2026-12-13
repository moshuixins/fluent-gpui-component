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
