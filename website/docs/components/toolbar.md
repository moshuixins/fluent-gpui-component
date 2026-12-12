---
title: Toolbar
description: 工具栏、分组与专用按钮。
---

# Toolbar

<WasmDemo component="toolbar" />

工具栏、分组与专用按钮。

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
