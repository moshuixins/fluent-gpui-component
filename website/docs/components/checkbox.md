---
title: Checkbox
description: Checkbox 是复选框，有未选、已选和半选三种状态。
---

# Checkbox

Checkbox 是复选框，有未选、已选和半选三种状态。

<WasmDemo component="checkbox" />

## 用法

```rust
use fluent_components::{Checkbox, Checked, CheckboxSize};
use fluent_base::ControlSize;

Checkbox::new("terms")
    .label("Accept terms")
    .checked(Checked::Checked)
    .size(CheckboxSize::Medium);
```

三态：`Checked::Unchecked` / `Checked::Checked` / `Checked::Mixed`。`Mixed` 显示减号。
`on_change` 接收切换后的 `Checked`。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Checkbox

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 Checkbox。 |
| `checked` | `checked: impl Into<Checked>` | 接受 bool 或 Checked::Mixed。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `label_position` | `position: LabelPosition` | 标签在控件之前还是之后。 |
| `size` | `size: CheckboxSize` | indicator 16 或 20px。 |
| `shape` | `shape: CheckboxShape` | 方形或圆形。 |
| `on_change` | `handler: impl Fn(Checked, &mut App)` | 值变化回调。 |

### 参数

#### Checked

Fluent 的 checked 三态。

| 取值 | 说明 |
|---|---|
| `Unchecked`（默认） | 未选中。 |
| `Checked` | 已选中。 |
| `Mixed` | Fluent 的 checked="mixed":部分选中。 |

#### CheckboxSize

Checkbox 尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Medium`（默认） | indicator 16×16(默认)。 |
| `Large` | indicator 20×20。 |

#### CheckboxShape

Checkbox 形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Square`（默认） | 2px 圆角(默认)。 |
| `Circular` | 全圆。 |

#### LabelPosition

Checkbox 的标签位置。对应 Fluent Checkbox 的 labelPosition。

| 取值 | 说明 |
|---|---|
| `After`（默认） | 位于后面。 |
| `Before` | 位于前面。 |
