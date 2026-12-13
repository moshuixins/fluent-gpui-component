---
title: Combobox
description: Combobox 把输入框和选项列表放在一起。输入文字可以过滤选项，也可以直接提交自由文本。
---

# Combobox

Combobox 把输入框和选项列表放在一起。输入文字可以过滤选项，也可以直接提交自由文本。

<WasmDemo component="combobox" />

## 用法

可编辑输入 + Listbox：

```rust
use fluent_components::Combobox;

Combobox::new("city")
    .option("seattle", "Seattle")
    .option("shanghai", "Shanghai")
    .on_change(|text, _, _| { /* 由调用方过滤 */ });
```

`multiselect`、`freeform`、`clearable`；Down/Up 移动、Enter 提交、Esc 恢复输入。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Combobox

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Combobox。 |
| `option` | `value: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 添加一个选项。 |
| `options` | `options: impl IntoIterator<Item = SelectOption>` | 批量添加选项。 |
| `selected_options` | `options: I`<br>`I: IntoIterator<Item = S>` | 设置受控选中项。 |
| `default_selected_options` | `options: I`<br>`I: IntoIterator<Item = S>` | 设置初始选中项。 |
| `multiselect` | `multiselect: bool` | 允许选择多项。 |
| `freeform` | `freeform: bool` | 允许提交列表外的文本(Enter 提交)。 |
| `clearable` | `clearable: bool` | 显示清除按钮。 |
| `placeholder` | `placeholder: impl Into<SharedString>` | 设置占位文本。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 标记为校验失败。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `width` | `width: f32` | 固定输入框宽度；默认填满父容器。 |
| `open` | `open: bool` | 受控开合。 |
| `default_open` | `open: bool` | 设置初始是否打开。 |
| `on_option_select` | `handler: impl Fn(DropdownOptionSelect, &mut Window, &mut App)` | 选中选项回调。 |
| `on_submit_text` | `handler: impl Fn(SharedString, &mut Window, &mut App)` | freeform 文本按 Enter 提交时回调(用于 TimePicker 解析时间)。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |
| `on_change` | `handler: impl Fn(SharedString, &mut Window, &mut App)` | 输入文本变化(用于调用方过滤选项)。 |
