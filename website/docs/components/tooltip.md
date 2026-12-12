---
title: Tooltip
description: 工具提示。
---

# Tooltip

<WasmDemo component="tooltip" />

工具提示。

默认浅色气泡（normal），inverted 使用 BackgroundStatic：

```rust
use fluent_components::{Button, TooltipExt, TooltipOptions, TooltipRelationship};

Button::new("save").label("Save")
    .tooltip_text("Save changes");

Button::new("open").label("Open")
    .tooltip_with_options(
        TooltipOptions::new("Opens in a new window")
            .appearance(TooltipAppearance::Inverted)
            .with_arrow(true)
            .show_delay(std::time::Duration::from_millis(500))
            .relationship(TooltipRelationship::Description),
    );
```

富内容：

```rust
Button::new("info").label("Info")
    .tooltip_rich(|_, _| {
        div().child("Rich tooltip").child(Text::new("With more detail")).into_any_element()
    });
```

gpui tooltip 管线不支持受控 visible / positioning / hideDelay；悬停驱动、自动上下方定位。
