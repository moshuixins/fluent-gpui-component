---
title: Menu
description: Menu 是菜单，支持分组、分隔线、子菜单和快捷键提示。
---

# Menu

Menu 是菜单，支持分组、分隔线、子菜单和快捷键提示。

<WasmDemo component="menu" />

## 用法

```rust
use fluent_components::{Menu, MenuItem};

Menu::new("file-menu")
    .group_header("File")
    .action("New file", |_, _, _| {})
    .action("Open…", |_, _, _| {})
    .separator()
    .submenu("Recent", Menu::new("recent").action("a.rs", |_, _, _| {}))
    .push(MenuItem::new("Quit").on_click(|_, _, _| {}));
```

- 4px 面板、138–300 宽、shadow16
- checkbox / radio / switch / link / groupHeader / separator
- 子菜单 hover 自动展开（默认 500ms），离开延时收回；点击可切换
- 键盘 roving、首字母跳转、Home/End、左右展开/收起
