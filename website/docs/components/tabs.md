---
title: Tabs
description: Tabs 把内容分成几页，一次只显示一页。
---

# Tabs

Tabs 把内容分成几页，一次只显示一页。

<WasmDemo component="tabs" />

## 用法

```rust
use fluent_components::{Tabs, TabSize, TabsAppearance};

Tabs::new("settings")
    .size(TabSize::Medium)
    .appearance(TabsAppearance::Transparent)
    .selected(0)
    .on_change(|index, _| println!("tab {index}"))
    .tab("General")
    .tab("Privacy")
    .tab("Advanced");
```

4 种 appearance：transparent / subtle / subtle-circular / filled-circular。
指示条 3px，由 strip 层统一绘制，用 300ms spring 跨 tab 滑动。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Tabs

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Tabs。 |
| `vertical` | — | 垂直排布。对应 Fluent 的 vertical。 |
| `size` | `size: TabSize` | 设置尺寸。 |
| `appearance` | `appearance: TabsAppearance` | 设置外观。 |
| `selected` | `index: usize` | 设置当前选中的标签页索引。 |
| `on_change` | `handler: impl Fn(usize, &mut App)` | 值变化回调。 |
| `tab` | `label: impl Into<SharedString>` | 添加一个标签页。 |

### 参数

#### TabSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### TabsAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Transparent`（默认） | 完全透明。 |
| `Subtle` | 低强调样式。 |
| `SubtleCircular` | 胶囊形，浅底；选中项为品牌浅底 + 品牌描边。 |
| `FilledCircular` | 胶囊形，中性底；选中项为品牌实心。 |
