---
title: Select
description: Select 是下拉选择，选项列表由组件自己绘制，不依赖系统菜单。
---

# Select

Select 是下拉选择，选项列表由组件自己绘制，不依赖系统菜单。

<WasmDemo component="select" />

## 用法

```rust
use fluent_components::{Select, SelectOption};

Select::new("fruit")
    .option(SelectOption::new("apple", "Apple"))
    .option(SelectOption::new("banana", "Banana"))
    .value("apple")
    .on_change(|value, _, _| println!("{value}"));
```

自绘 Listbox：4px 圆角、shadow16、宽度跟随触发器；Down/Up、Home/End、字母跳转、Enter 提交、Esc 取消。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Select

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Select。 |
| `option` | `value: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 添加一个选项。 |
| `options` | `options: impl IntoIterator<Item = SelectOption>` | 批量添加选项。 |
| `value` | `value: impl Into<SharedString>` | 设置受控选中值。 |
| `default_value` | `value: impl Into<SharedString>` | 设置初始选中值。 |
| `placeholder` | `placeholder: impl Into<SharedString>` | 设置占位文本。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 标记为校验失败。 |
| `icon` | `icon: impl IntoElement` | 替换右侧的下拉箭头(React 的 icon slot)。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_change` | `handler: impl Fn(SharedString, &mut Window, &mut App)` | 值变化回调。 |

#### SelectOption

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `value: impl Into<SharedString>`<br>`label: impl Into<SharedString>` | 创建 SelectOption。 |
| `disabled` | `disabled: bool` | 选项不可选(仍显示，键盘和鼠标都会跳过)。 |
