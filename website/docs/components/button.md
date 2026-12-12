---
title: Button
description: 支持 appearance × color × shape × size 的按钮。
---

# Button

<WasmDemo component="button" />

支持 appearance × color × shape × size 的按钮。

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
