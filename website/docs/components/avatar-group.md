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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### AvatarGroup

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 AvatarGroup。 |
| `layout` | `layout: AvatarGroupLayout` | 设置布局。 |
| `size` | `size: AvatarSize` | 设置尺寸。 |
| `avatar` | `avatar: impl IntoElement` | 添加头像。 |
| `max` | `max: usize` | 最展示多少个，其余折叠为 +N。 |
| `overflow` | `overflow: impl IntoElement` | 自定义溢出内容(替代默认 +N 圆形头像)。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_overflow_click` | `handler: impl Fn(usize, &mut Window, &mut App)` | 溢出头像被点击/键盘激活时回调隐藏人数。 |

### 参数

#### AvatarGroupLayout

排列方式。对应 Fluent 的 layout。

| 取值 | 说明 |
|---|---|
| `Stack`（默认） | 叠放。 |
| `Spread` | 平铺。 |
| `Pie` | Fluent 扇形布局：根圆裁剪，2 槽位左右对半、3 槽位左半圆 + 两个四分之一；右侧槽位因 gpui 无 transform 以完整子元素裁剪替代缩放。 |
