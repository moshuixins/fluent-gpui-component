---
title: 操作
description: Button、ToggleButton、CompoundButton、MenuButton 与 SplitButton。
---

# 操作

## Button

```rust
use fluent_components::{Button, ButtonColor, ButtonShape};
use fluent_base::ControlSize;

Button::new("save")
    .label("Save")
    .primary()
    .on_click(|_, _, _| println!("saved"));
```

### appearance × color × shape

Fluent 的 `danger` 属于 **color**，不是 appearance：

```rust
Button::new("delete").label("Delete").primary().danger();
Button::new("more").label("More").outline();
Button::new("icon").icon(Icon::new(IconName::Dismiss)).aria_label("Close");
```

| 轴 | 取值 |
|---|---|
| appearance | secondary（默认）/ primary / outline / subtle / transparent |
| color | neutral（默认）/ brand / danger |
| shape | rounded（默认）/ circular / square |
| size | small 24 / medium 32 / large 40 |

按钮支持 `disabled`、`disabled_focusable`、`icon`、`icon_position`、`aria_label`、`tooltip_text`。
只有图标时自动使用 icon-only 尺寸。

### 视觉

- minWidth 64 / 96
- 圆角 2 / 4 / 6
- 1px 边框 + 焦点 1px + 1px inset
- hover / pressed 100ms `durationFaster` cubic 插值

## ToggleButton

```rust
use fluent_components::ToggleButton;

ToggleButton::new("bold")
    .label("Bold")
    .checked(true)
    .on_click(|_, _, _| {});
```

`checked` 使用 Fluent selected 配色；`is_accessible(true)` 改为品牌实心以保证对比度。

## CompoundButton

双行按钮，主文字 + 第二行说明：

```rust
use fluent_components::CompoundButton;

CompoundButton::new("export")
    .label("Export")
    .secondary_content("Download as CSV")
    .icon(Icon::new(IconName::ArrowRight));
```

## MenuButton

```rust
use fluent_components::MenuButton;

MenuButton::new("actions")
    .label("Actions")
    .expanded(false);
```

后置 ChevronDown；展开时使用 selected 配色。菜单由外部 `Menu` / `Popover` 控制。

## SplitButton

```rust
use fluent_components::SplitButton;

SplitButton::new("run")
    .label("Run")
    .primary()
    .on_click(|_, _, _| {});
```

主段与菜单段共享圆角，中缝 1px 分隔线；菜单段最小宽 24/32/40。

## 键盘与无障碍

- Enter / Space 激活
- 禁用按钮不进入 Tab 序；`disabled_focusable` 仍可聚焦但不响应激活
- 可见 label 自动成为 accessible name；icon-only 必须设置 `aria_label`
