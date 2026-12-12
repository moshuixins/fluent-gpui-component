---
title: Avatar
description: 用户头像。
---

# Avatar

<WasmDemo component="avatar" />

用户头像。

```rust
use fluent_components::{Avatar, AvatarColor, AvatarShape, AvatarSize};

Avatar::new("ada")
    .name("Ada Lovelace")
    .color(AvatarColor::Brand)
    .size(AvatarSize::Size48)
    .shape(AvatarShape::Circular);
```

13 档尺寸、image → icon → initials → name 回退、presence 角标与 active ring。
