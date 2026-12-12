---
title: 展示
description: Text、Divider、Icon、Avatar、Tag、MessageBar、Badge、Card、Progress、Spinner 与 Skeleton。
---

# 展示

## Text

```rust
use fluent_components::{Text, TextAlign, TextFont, TextSize, TextWeight};

Text::new("Display")
    .size(TextSize::S600)
    .weight(TextWeight::Semibold);

Text::new("1234567890").font(TextFont::Numeric);
Text::new("Body copy").align(TextAlign::Start).wrap(true);
```

字号 100–600 与 Fluent `typographyStyles` 逐档一致；支持 base / monospace / numeric 三种字族。
gpui 没有 text-justify，`align=justify` 退化为 start。

## Divider

```rust
use fluent_components::{Divider, DividerAlignContent};

Divider::new();
Divider::new().content(Text::new("Section"));
Divider::new().content(Text::new("End")).align_content(DividerAlignContent::End);
```

横向 1px；纵向带内容时 minHeight 84，上下 inset 12px。

## Icon

```rust
use fluent_components::{Icon, IconName, IconStyle};

Icon::new(IconName::Checkmark).size(16.0);
Icon::new(IconName::Calendar).style(IconStyle::Color);
```

完整 Fluent System Icons；未引用图标由链接器自动裁剪。详见[图标指南](../guide/icons)。

## Image

```rust
use fluent_components::{Image, ImageFit, ImageShape};

Image::new("cover.jpg")
    .fit(ImageFit::Cover)
    .shape(ImageShape::Rounded)
    .bordered(true);
```

`Img` 不支持 alt；需要读屏名称时由外层语义容器补充。

## Avatar

```rust
use fluent_components::{Avatar, AvatarColor, AvatarShape, AvatarSize};

Avatar::new("ada")
    .name("Ada Lovelace")
    .color(AvatarColor::Brand)
    .size(AvatarSize::Size48)
    .shape(AvatarShape::Circular);
```

13 档尺寸、image → icon → initials → name 回退、presence 角标与 active ring。

## AvatarGroup

```rust
use fluent_components::{AvatarGroup, AvatarGroupLayout};

AvatarGroup::new("team")
    .layout(AvatarGroupLayout::Stack)
    .max(4)
    .avatar(avatar1)
    .avatar(avatar2);
```

stack / spread / pie 三种布局；pie 支持 1/2/3 槽位，超过 3 人自动并入 `+N`。

## Persona

```rust
use fluent_components::Persona;

Persona::new()
    .avatar(avatar)
    .primary_text("Ada Lovelace")
    .secondary_text("Mathematician")
    .tertiary_text("London");
```

## Tag / InteractionTag / TagGroup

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

## MessageBar

```rust
use fluent_components::{MessageBar, MessageBarIntent, MessageBarLayout};

MessageBar::new("saved")
    .intent(MessageBarIntent::Success)
    .layout(MessageBarLayout::Singleline)
    .title("Changes saved")
    .dismissible(true);
```

意图使用 status subtle 背景与 Fluent filled 图标；支持正文、操作槽与关闭。

## Badge / CounterBadge / PresenceBadge

```rust
use fluent_components::{
    Badge, BadgeAppearance, BadgeColor, CounterBadge, PresenceBadge, PresenceStatus,
};

Badge::new("New").appearance(BadgeAppearance::Filled).color(BadgeColor::Brand);
CounterBadge::new(12).overflow_count(99);
PresenceBadge::new(PresenceStatus::Available);
```

CounterBadge 支持 `dot` / `showZero`；PresenceBadge 7 种状态、6 档尺寸。

## Card / CardHeader / CardPreview / CardFooter

```rust
use fluent_components::{Card, CardHeader, CardPreview, CardFooter, Button};

Card::new()
    .child(
        CardHeader::new()
            .header("Card title")
            .description("Supporting text")
            .action(Button::new("more").label("More")),
    )
    .child(CardPreview::new().child(image))
    .child(CardFooter::new().action(Button::new("open").label("Open")));
```

CardHeader 使用 Fluent 三列语义：图片固定列 + 文字 1fr + action 固定列。
appearance filled / filled-alternative / outline / subtle；floating、selected、horizontal。

## Progress / Spinner / Skeleton

```rust
use fluent_components::{
    Progress, ProgressColor, ProgressShape, ProgressThickness,
    Skeleton, SkeletonShape, Spinner, SpinnerSize, SpinnerLabelPosition,
};

Progress::new(64.0)
    .max(100.0)
    .thickness(ProgressThickness::Medium)
    .shape(ProgressShape::Rounded)
    .color(ProgressColor::Brand);

Spinner::new()
    .size(SpinnerSize::Medium)
    .label("Loading")
    .label_position(SpinnerLabelPosition::Below);

Skeleton::new()
    .shape(SkeletonShape::Rounded)
    .size(12.0);
```

Progress indeterminate 3s 滑动；Spinner 1.5s 旋转 + 弧长往返；Skeleton wave 3s / pulse 1s。
