---
title: ToggleButton
description: ToggleButton 是带选中状态的按钮，按一下保持选中，再按一下取消。
---

# ToggleButton

ToggleButton 是带选中状态的按钮，按一下保持选中，再按一下取消。

<WasmDemo component="toggle-button" />

## 用法

```rust
use fluent_components::ToggleButton;

ToggleButton::new("bold")
    .label("Bold")
    .checked(true)
    .on_click(|_, _, _| {});
```

`checked` 使用 Fluent selected 配色；`is_accessible(true)` 改为品牌实心以保证对比度。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### ToggleButton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 ToggleButton。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `appearance` | `appearance: Appearance` | 设置外观。 |
| `color` | `color: ButtonColor` | 设置颜色。 |
| `shape` | `shape: ButtonShape` | 设置形状。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上禁用，但仍可聚焦。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `icon_position` | `position: IconPosition` | 设置图标在文字前还是后。 |
| `tooltip_text` | `tooltip: impl Into<SharedString>` | 设置悬停提示。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |
| `checked` | `checked: bool` | 选中态。 |
| `is_accessible` | `accessible: bool` | 选中态改用品牌填充，与普通按钮有足够对比度。 |
