---
title: AvatarGroup
description: AvatarGroup 把多个头像叠放在一起，超出数量的成员收进末尾的计数里。
---

# AvatarGroup

AvatarGroup 把多个头像叠放在一起，超出数量的成员收进末尾的计数里。

<WasmDemo component="avatar-group" />

## 用法

```rust
use fluent_components::{AvatarGroup, AvatarGroupLayout};

AvatarGroup::new("team")
    .layout(AvatarGroupLayout::Stack)
    .max(4)
    .avatar(avatar1)
    .avatar(avatar2);
```

stack / spread / pie 三种布局；pie 支持 1/2/3 槽位，超过 3 人自动并入 `+N`。
