---
title: SplitButton
description: SplitButton 把主动作和菜单分成两段：左边执行默认操作，右边展开更多操作。
---

# SplitButton

SplitButton 把主动作和菜单分成两段：左边执行默认操作，右边展开更多操作。

<WasmDemo component="split-button" />

## 用法

```rust
use fluent_components::SplitButton;

SplitButton::new("run")
    .label("Run")
    .primary()
    .on_click(|_, _, _| {});
```

主段与菜单段共享圆角，中缝 1px 分隔线；菜单段最小宽 24/32/40。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### SplitButton

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 SplitButton。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `aria_label` | `label: impl Into<SharedString>` | 主按钮的无障碍名称。 |
| `menu_aria_label` | `label: impl Into<SharedString>` | 菜单按钮的无障碍名称。 |
| `appearance` | `appearance: Appearance` | 设置外观。 |
| `shape` | `shape: ButtonShape` | 设置形状。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上禁用，但仍可聚焦。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `icon_position` | `position: IconPosition` | 设置图标在文字前还是后。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 主操作的点击回调。 |
| `color` | `color: ButtonColor` | 设置颜色。 |
| `primary` | — | 品牌实心 SplitButton(appearance primary + color brand)。 |
| `on_menu_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 菜单按钮的点击回调(通常用来开 Popover)。 |
