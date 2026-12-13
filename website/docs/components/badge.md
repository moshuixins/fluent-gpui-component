---
title: Badge
description: Badge 是短小的状态标记，可以带颜色，也可以只显示一个圆点。
---

# Badge

Badge 是短小的状态标记，可以带颜色，也可以只显示一个圆点。

<WasmDemo component="badge" />

::: info 相关
示例里也用到 CounterBadge、PresenceBadge。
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
