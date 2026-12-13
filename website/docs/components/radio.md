---
title: Radio
description: Radio 是单选按钮，通常放在 RadioGroup 里使用。
---

# Radio

Radio 是单选按钮，通常放在 RadioGroup 里使用。

<WasmDemo component="radio" />

::: info 相关
示例里也用到 RadioGroup。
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

#### Radio

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 Radio。 |
| `checked` | `checked: bool` | 设置选中态。 |
| `value` | `value: impl Into<SharedString>` | 组内标识。配合 crate::RadioGroup::value 的受控模式使用。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `label_position` | `position: RadioLabelPosition` | after(默认)/ below。 |
| `on_change` | `handler: impl Fn(bool, &mut App)` | 值变化回调。 |

### 参数

#### RadioLabelPosition

Radio 的标签位置。对应 Fluent Radio 的 labelPosition。

| 取值 | 说明 |
|---|---|
| `After`（默认） | 位于后面。 |
| `Below` | 标签在圆点下方。 |
