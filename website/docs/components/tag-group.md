---
title: TagGroup
description: TagGroup 把多个标签排在一起，可以限制显示数量。
---

# TagGroup

TagGroup 把多个标签排在一起，可以限制显示数量。

<WasmDemo component="tag-group" />

::: info 相关
示例里也用到 Tag、InteractionTag。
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

#### TagGroup

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 TagGroup。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
