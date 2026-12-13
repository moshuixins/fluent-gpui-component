---
title: RadioGroup
description: RadioGroup 把一组 Radio 放在一起，保证同时只选中一个。
---

# RadioGroup

RadioGroup 把一组 Radio 放在一起，保证同时只选中一个。

<WasmDemo component="radio-group" />

::: info 相关
示例里也用到 Radio。
:::

## 用法

```rust
use fluent_components::{Radio, RadioGroup};

RadioGroup::new("plan")
    .value("pro")
    .on_change(|value, _| println!("{value}"))
    .child(Radio::new("free").value("free").label("Free"))
    .child(Radio::new("pro").value("pro").label("Pro"));
```

RadioGroup 是单一 Tab 停靠点，方向键循环，Space 选择。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### RadioGroup

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 RadioGroup。 |
| `vertical` | — | 垂直排布(默认)。对应 Fluent 的 layout="vertical"。 |
| `horizontal` | — | 水平排布。对应 Fluent 的 layout="horizontal"。 |
| `value` | `value: impl Into<SharedString>` | 受控当前值。与子 Radio 的 value 比较得出选中项。 |
| `on_change` | `handler: impl Fn(SharedString, &mut App)` | 选中项变化时上报**新值**。受控模式下会覆盖单个 Radio 的 on_change。 |
| `child` | `radio: Radio` | 添加一个选项。  受控模式下，这里根据组的 value 决定该项是否选中，并把组的回调接到它上面 —— 所以单个 Radio 不需要写 checked / on_change。 |
