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
