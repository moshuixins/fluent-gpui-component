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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Badge

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `content: impl Into<SharedString>` | 创建 Badge。 |
| `dot` | `color: BadgeColor` | 纯色圆点，不带文字(用于未读数等)。 |
| `appearance` | `appearance: BadgeAppearance` | 设置外观。 |
| `color` | `color: BadgeColor` | 设置颜色。 |
| `shape` | `shape: BadgeShape` | 设置形状。 |
| `size` | `size: BadgeSize` | 设置尺寸。 |
| `icon` | `icon: impl IntoElement` | 图标。Fluent 的 icon。 |
| `icon_position` | `position: IconPosition` | 图标在文字前(默认)还是后。 |

### 参数

#### BadgeAppearance

填充方式。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Filled`（默认） | 实心填充。 |
| `Tint` | 浅色底。 |
| `Ghost` | 无底，悬停时出现背景。 |
| `Outline` | 描边样式。 |

#### BadgeColor

语义色。对应 Fluent 的 color。

| 取值 | 说明 |
|---|---|
| `Brand`（默认） | 品牌色。 |
| `Danger` | 危险色。 |
| `Important` | 重要提示色。 |
| `Informative` | 信息色。 |
| `Severe` | 严重提示色。 |
| `Subtle` | 低强调样式。 |
| `Success` | 成功色。 |
| `Warning` | 警告色。 |

#### BadgeShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Circular`（默认） | 圆形。 |
| `Rounded` | 圆角。 |
| `Square` | 方角。 |

#### BadgeSize

尺寸。对应 Fluent 的 size。tiny 是一个纯色圆点，不带文字。

| 取值 | 说明 |
|---|---|
| `Tiny` | 小号尺寸。 |
| `ExtraSmall` | 更小尺寸。 |
| `Small`（默认） | 小尺寸。 |
| `Medium` | 中尺寸。 |
| `Large` | 大尺寸。 |
| `ExtraLarge` | 更大尺寸。 |
