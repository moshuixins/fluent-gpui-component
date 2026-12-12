---
title: PresenceBadge
description: 在线状态徽标。
---

# PresenceBadge

<WasmDemo component="presence-badge" />

在线状态徽标。

::: info 相关
本页代码片段也包含 Badge, CounterBadge 的用法。
:::

```rust
use fluent_components::{
    Badge, BadgeAppearance, BadgeColor, CounterBadge, PresenceBadge, PresenceStatus,
};

Badge::new("New").appearance(BadgeAppearance::Filled).color(BadgeColor::Brand);
CounterBadge::new(12).overflow_count(99);
PresenceBadge::new(PresenceStatus::Available);
```

CounterBadge 支持 `dot` / `showZero`；PresenceBadge 7 种状态、6 档尺寸。
