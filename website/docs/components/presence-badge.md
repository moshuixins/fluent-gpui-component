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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### PresenceBadge

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `status: PresenceStatus` | 创建 PresenceBadge。 |
| `status` | `status: PresenceStatus` | 设置在线状态。 |
| `size` | `size: PresenceSize` | 设置尺寸。 |

### 参数

#### PresenceStatus

在线状态。对应 Fluent 的 PresenceBadge.status。

| 取值 | 说明 |
|---|---|
| `Available`（默认） | 可用。 |
| `Away` | 离开。 |
| `Busy` | 忙碌。 |
| `DoNotDisturb` | 勿扰。 |
| `Offline` | 离线。 |
| `OutOfOffice` | 外出。 |
| `Unknown` | 未知。 |

#### PresenceSize

在线徽标尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Tiny` | 小号尺寸。 |
| `ExtraSmall` | 更小尺寸。 |
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |
| `ExtraLarge` | 更大尺寸。 |
