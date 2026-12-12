---
title: AvatarGroup
description: 头像叠放、平铺与饼图。
---

# AvatarGroup

<WasmDemo component="avatar-group" />

头像叠放、平铺与饼图。

```rust
use fluent_components::{AvatarGroup, AvatarGroupLayout};

AvatarGroup::new("team")
    .layout(AvatarGroupLayout::Stack)
    .max(4)
    .avatar(avatar1)
    .avatar(avatar2);
```

stack / spread / pie 三种布局；pie 支持 1/2/3 槽位，超过 3 人自动并入 `+N`。
