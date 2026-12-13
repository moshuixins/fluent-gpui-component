---
title: CounterBadge
description: CounterBadge 是显示数字的徽标，超过上限时显示 99+。
---

# CounterBadge

CounterBadge 是显示数字的徽标，超过上限时显示 99+。

<WasmDemo component="counter-badge" />

::: info 相关
示例里也用到 Badge、PresenceBadge。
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
