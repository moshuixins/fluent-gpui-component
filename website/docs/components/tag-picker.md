---
title: TagPicker
description: TagPicker 用 Tag 显示已选项，适合选多个人或标签。
---

# TagPicker

TagPicker 用 Tag 显示已选项，适合选多个人或标签。

<WasmDemo component="tag-picker" />

## 用法

```rust
use fluent_components::{TagPicker, TagPickerSelectionMode};

TagPicker::new("people")
    .option("ada", "Ada Lovelace")
    .option("grace", "Grace Hopper")
    .selection_mode(TagPickerSelectionMode::Multiselect);
```

选中项以 Tag 排在输入框内；输入过滤由 `on_change` 驱动。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### TagPicker

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 TagPicker。 |
| `option` | `value: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 添加一个选项。 |
| `options` | `options: impl IntoIterator<Item = SelectOption>` | 批量添加选项。 |
| `group_header` | `label: impl Into<SharedString>` | 在当前位置插入分组标题(TagPickerOptionGroup)。 |
| `group` | `label: impl Into<SharedString>`<br>`options: impl IntoIterator<Item = SelectOption>` | 分组标题 + 该组选项。 |
| `selected_options` | `values: I`<br>`I: IntoIterator<Item = S>` | 设置受控选中项。 |
| `default_selected_options` | `values: I`<br>`I: IntoIterator<Item = S>` | 设置初始选中项。 |
| `selection_mode` | `mode: TagPickerSelectionMode` | 设置选择模式。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `placeholder` | `placeholder: impl Into<SharedString>` | 设置占位文本。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 标记为校验失败。 |
| `open` | `open: bool` | 设置受控开合状态。 |
| `default_open` | `open: bool` | 设置初始是否打开。 |
| `width` | `width: f32` | 设置宽度。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_selection_change` | `handler: impl Fn(Vec<SharedString>, &mut Window, &mut App)` | 选择变化回调。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |

### 参数

#### TagPickerSelectionMode

选择模式。对应 selectionMode。

| 取值 | 说明 |
|---|---|
| `Single` | 单选。 |
| `Multiselect`（默认） | 多选。 |
