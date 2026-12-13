---
title: Dropdown
description: Dropdown 是下拉选择，支持多选、清除和分组。
---

# Dropdown

Dropdown 是下拉选择，支持多选、清除和分组。

<WasmDemo component="dropdown" />

## 用法

```rust
use fluent_components::Dropdown;

Dropdown::new("tags")
    .option("design", "Design")
    .option("code", "Code")
    .multiselect(true)
    .clearable(true);
```

单选提交后关闭；多选保持展开；分组使用 `OptionGroup` / `Divider`。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Dropdown

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Dropdown。 |
| `option` | `value: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 添加一个选项。 |
| `options` | `options: impl IntoIterator<Item = SelectOption>` | 批量添加选项。 |
| `group` | `label: impl Into<SharedString>`<br>`options: impl IntoIterator<Item = SelectOption>` | 一个分组标题 + 一组选项。 |
| `divider` | — | 选项之间的分隔线。 |
| `selected_options` | `options: I`<br>`I: IntoIterator<Item = S>` | 设置受控选中项。 |
| `default_selected_options` | `options: I`<br>`I: IntoIterator<Item = S>` | 设置初始选中项。 |
| `multiselect` | `multiselect: bool` | 允许选择多项。 |
| `clearable` | `clearable: bool` | 有选中项时，悬停把箭头换成清除按钮。 |
| `placeholder` | `placeholder: impl Into<SharedString>` | 设置占位文本。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 标记为校验失败。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_option_select` | `handler: impl Fn(DropdownOptionSelect, &mut Window, &mut App)` | 选中选项回调。 |

### 类型

#### DropdownOptionSelect

onOptionSelect 的数据(Dropdown / Combobox 共用)。 清除时 option_value / option_text 为 None。

| 字段 | 类型 |
|---|---|
| `option_value` | `Option<SharedString>` |
| `option_text` | `Option<SharedString>` |
| `selected_options` | `Vec<SharedString>` |
