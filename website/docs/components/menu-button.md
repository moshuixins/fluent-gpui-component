---
title: MenuButton
description: 带下拉指示的按钮。
---

# MenuButton

<WasmDemo component="menu-button" />

带下拉指示的按钮。

```rust
use fluent_components::MenuButton;

MenuButton::new("actions")
    .label("Actions")
    .expanded(false);
```

后置 ChevronDown；展开时使用 selected 配色。菜单由外部 `Menu` / `Popover` 控制。
