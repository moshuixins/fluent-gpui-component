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
