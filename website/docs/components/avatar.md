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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Avatar

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Avatar。 |
| `size` | `size: AvatarSize` | 设置尺寸。 |
| `shape` | `shape: AvatarShape` | 设置形状。 |
| `color` | `color: AvatarColor` | 设置颜色。 |
| `name` | `name: impl Into<SharedString>` | 完整名字：用于 aria-label、推导首字母与 Colorful 的哈希。 |
| `initials` | `initials: impl Into<SharedString>` | 显式首字母(优先于从 name 推导)。 |
| `image` | `source: impl Into<ImageSource>` | 设置头像图片。 |
| `icon` | `icon: impl IntoElement` | 无图片/首字母时显示的自定义图标。 |
| `presence` | `status: PresenceStatus` | 设置在线状态角标。 |
| `badge` | `status: PresenceStatus` | Fluent 的 badge 槽：等同于 Self::presence。 |
| `background` | `color: Color` | 覆盖计算出的底色/前景色。 |
| `foreground` | `color: Color` | 设置文字色。 |
| `active` | `active: bool` | 激活/非激活态。None 为普通态，Some(false) 会降低透明度并隐藏环/阴影。 |
| `active_appearance` | `appearance: AvatarActiveAppearance` | 激活态外观：Ring(默认)或 Shadow。 |

### 参数

#### AvatarSize

头像尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Size16` | 16px。 |
| `Size20` | 20px。 |
| `Size24` | 24px。 |
| `Size28` | 28px。 |
| `Size32`（默认） | 32px。 |
| `Size36` | 36px。 |
| `Size40` | 40px。 |
| `Size48` | 48px。 |
| `Size56` | 56px。 |
| `Size64` | 64px。 |
| `Size72` | 72px。 |
| `Size96` | 96px。 |
| `Size120` | 120px。 |

#### AvatarShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Circular`（默认） | 圆形。 |
| `Square` | 方角。 |

#### AvatarColor

首字母颜色。对应 Fluent 的 color。  只列出本库调色板里已有的 shared 色;Colorful 按名字哈希从这些颜色中挑。

| 取值 | 说明 |
|---|---|
| `Brand` | 品牌色。 |
| `Neutral`（默认） | 中性色。 |
| `Colorful` | 多彩配色。 |
| `Red` | 红色。 |
| `Orange` | 橙色。 |
| `Yellow` | 黄色。 |
| `Marigold` | 金盏花色。 |
| `Green` | 绿色。 |
| `Berry` | 莓果色。 |

#### AvatarActiveAppearance

激活态外观。对应 activeAppearance。

| 取值 | 说明 |
|---|---|
| `Ring`（默认） | 用外圈表示活动状态。 |
| `Shadow` | 用阴影表示活动状态。 |
