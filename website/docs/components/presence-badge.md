---
title: PresenceBadge
description: PresenceBadge 显示在线状态，比如可用、离开、忙碌和离线。
---

# PresenceBadge

PresenceBadge 显示在线状态，比如可用、离开、忙碌和离线。

<WasmDemo component="presence-badge" />

::: info 相关
示例里也用到 Badge、CounterBadge。
:::

## 用法

```rust
use fluent_components::{
    Badge, BadgeAppearance, BadgeColor, CounterBadge, PresenceBadge, PresenceStatus,
};

Badge::new("New").appearance(BadgeAppearance::Filled).color(BadgeColor::Brand);
CounterBadge::new(12).overflow_count(99);
PresenceBadge::new(PresenceStatus::Available);
```

CounterBadge 支持 `dot` / `showZero`；PresenceBadge 7 种状态、6 档尺寸。
