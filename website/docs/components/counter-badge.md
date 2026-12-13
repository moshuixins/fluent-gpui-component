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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### CounterBadge

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `count: u32` | 创建 CounterBadge。 |
| `overflow_count` | `overflow_count: u32` | 设置超过多少后显示为上限值。 |
| `show_zero` | `show_zero: bool` | 数值为 0 时是否显示。 |
| `dot` | `dot: bool` | 只显示一个圆点(不显示数字)。 |
| `appearance` | `appearance: BadgeAppearance` | 设置外观。 |
| `color` | `color: BadgeColor` | 设置颜色。 |
| `shape` | `shape: BadgeShape` | 设置形状。 |
| `size` | `size: BadgeSize` | 设置尺寸。 |
