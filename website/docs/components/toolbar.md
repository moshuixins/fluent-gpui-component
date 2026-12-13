---
title: Toolbar
description: Toolbar 把一组操作排成一行，可以分组、加分隔线和放切换按钮。
---

# Toolbar

Toolbar 把一组操作排成一行，可以分组、加分隔线和放切换按钮。

<WasmDemo component="toolbar" />

## 用法

```rust
use fluent_components::{
    Toolbar, ToolbarButton, ToolbarGroup, ToolbarSize, ToolbarToggleButton,
};

Toolbar::new("editor-toolbar")
    .size(ToolbarSize::Small)
    .button(ToolbarButton::new("undo").label("Undo"))
    .divider()
    .group(
        ToolbarGroup::new()
            .toggle_button(ToolbarToggleButton::new("bold").label("B").checked(true)),
    );
```

专用按钮的控件高度随 Toolbar `size` 同步（24/32/40）；方向键循环焦点。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Toolbar

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<gpui::ElementId>` | 创建 Toolbar。 |
| `vertical` | `vertical: bool` | 使用纵向布局。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `size` | `size: ToolbarSize` | 尺寸：small / medium(默认)/ large,同时决定容器的 padding 与 专用按钮的控件高度。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |
| `button` | `button: ToolbarButton` | 添加普通按钮。 |
| `toggle_button` | `button: ToolbarToggleButton` | 添加切换按钮。 |
| `radio_button` | `button: ToolbarRadioButton` | 添加单选按钮。 |
| `group` | `group: ToolbarGroup` | 添加一组。 |
| `divider` | — | 子项之间的分隔线。 |

#### ToolbarButton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<gpui::ElementId>` | 创建 ToolbarButton。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `icon_position` | `position: IconPosition` | 设置图标在文字前还是后。 |
| `appearance` | `appearance: Appearance` | 设置外观。 |
| `color` | `color: ButtonColor` | 设置颜色。 |
| `shape` | `shape: ButtonShape` | 设置形状。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上禁用，但仍可聚焦。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `tooltip_text` | `tooltip: impl Into<SharedString>` | 设置悬停提示。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |

#### ToolbarToggleButton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<gpui::ElementId>` | 创建 ToolbarToggleButton。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `icon_position` | `position: IconPosition` | 设置图标在文字前还是后。 |
| `appearance` | `appearance: Appearance` | 设置外观。 |
| `color` | `color: ButtonColor` | 设置颜色。 |
| `shape` | `shape: ButtonShape` | 设置形状。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上禁用，但仍可聚焦。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `tooltip_text` | `tooltip: impl Into<SharedString>` | 设置悬停提示。 |
| `checked` | `checked: bool` | 设置选中态。 |
| `is_accessible` | `accessible: bool` | 选中态是否使用品牌填充。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |

#### ToolbarRadioButton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<gpui::ElementId>` | 创建 ToolbarRadioButton。 |
| `name` | `name: impl Into<SharedString>` | 单选组名称。对应 Fluent 的 name。 |
| `value` | `value: impl Into<SharedString>` | 单选值。对应 Fluent 的 value。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `icon_position` | `position: IconPosition` | 设置图标在文字前还是后。 |
| `appearance` | `appearance: Appearance` | 设置外观。 |
| `color` | `color: ButtonColor` | 设置颜色。 |
| `shape` | `shape: ButtonShape` | 设置形状。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上禁用，但仍可聚焦。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `tooltip_text` | `tooltip: impl Into<SharedString>` | 设置悬停提示。 |
| `checked` | `checked: bool` | 设置选中态。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |

#### ToolbarGroup

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 ToolbarGroup。 |
| `vertical` | `vertical: bool` | 使用纵向布局。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |
| `button` | `button: ToolbarButton` | 添加普通按钮。 |
| `toggle_button` | `button: ToolbarToggleButton` | 添加切换按钮。 |
| `radio_button` | `button: ToolbarRadioButton` | 添加单选按钮。 |
| `divider` | — | 添加分隔线。 |

### 参数

#### ToolbarSize

工具栏尺寸。对应 Fluent Toolbar 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |
