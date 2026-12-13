---
title: MenuButton
description: MenuButton 是带下拉箭头的按钮，点击后打开菜单。
---

# MenuButton

MenuButton 是带下拉箭头的按钮，点击后打开菜单。

<WasmDemo component="menu-button" />

## 用法

```rust
use fluent_components::MenuButton;

MenuButton::new("actions")
    .label("Actions")
    .expanded(false);
```

后置 ChevronDown；展开时使用 selected 配色。菜单由外部 `Menu` / `Popover` 控制。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### MenuButton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 MenuButton。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `appearance` | `appearance: Appearance` | 设置外观。 |
| `shape` | `shape: ButtonShape` | 设置形状。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上禁用，但仍可聚焦。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `tooltip_text` | `tooltip: impl Into<SharedString>` | 设置悬停提示。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |
| `expanded` | `expanded: bool` | 菜单是否展开(展开时用 selected 配色)。 |
