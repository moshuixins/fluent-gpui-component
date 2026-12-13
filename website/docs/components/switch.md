---
title: Switch
description: Switch 是开关，用来切换一个立即生效的选项。
---

# Switch

Switch 是开关，用来切换一个立即生效的选项。

<WasmDemo component="switch" />

## 用法

```rust
use fluent_components::{Switch, SwitchSize};

Switch::new("wifi")
    .label("Wi-Fi")
    .checked(true)
    .size(SwitchSize::Medium)
    .on_change(|on, _| println!("{on}"));
```

尺寸 small 32×16 / medium 40×20；thumb 200ms spring 过渡。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Switch

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 Switch。 |
| `checked` | `checked: bool` | 设置选中态。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `label_position` | `position: SwitchLabelPosition` | above / after(默认)/ before。 |
| `size` | `size: SwitchSize` | small / medium(默认)。 |
| `on_change` | `handler: impl Fn(bool, &mut App)` | 值变化回调。 |

### 参数

#### SwitchSize

Switch 尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 32×16 轨道。 |
| `Medium`（默认） | 40×20 轨道(默认)。 |

#### SwitchLabelPosition

Switch 的标签位置。对应 Fluent Switch 的 labelPosition。

| 取值 | 说明 |
|---|---|
| `Above` | 标签在轨道上方。 |
| `After`（默认） | 位于后面。 |
| `Before` | 位于前面。 |
