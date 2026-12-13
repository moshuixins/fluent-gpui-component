---
title: Avatar
description: Avatar 显示用户头像。没有图片时，按姓名首字母或图标回退。
---

# Avatar

Avatar 显示用户头像。没有图片时，按姓名首字母或图标回退。

<WasmDemo component="avatar" />

## 用法

```rust
use fluent_components::{Avatar, AvatarColor, AvatarShape, AvatarSize};

Avatar::new("ada")
    .name("Ada Lovelace")
    .color(AvatarColor::Brand)
    .size(AvatarSize::Size48)
    .shape(AvatarShape::Circular);
```

13 档尺寸、image → icon → initials → name 回退、presence 角标与 active ring。
