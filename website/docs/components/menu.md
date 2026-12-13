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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Menu

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Menu。 |
| `hover_delay` | `delay: Duration` | 子菜单 hover 开/合的延迟。对应 Fluent Menu 的 hoverDelay,默认 500ms。 |
| `open_on_hover` | `open_on_hover: bool` | 是否允许悬停展开子菜单。对应 Fluent 子菜单默认的 openOnHover=true。 |
| `item` | `label: impl Into<SharedString>` | 追加一个普通项。 |
| `push` | `item: MenuItem` | 追加一个完整配置的菜单项。 |
| `action` | `label: impl Into<SharedString>`<br>`handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 添加一个操作按钮。 |
| `checkbox` | `label: impl Into<SharedString>`<br>`checked: bool`<br>`handler: impl Fn(bool, &mut App)` | 复选项。 |
| `radio` | `label: impl Into<SharedString>`<br>`checked: bool`<br>`handler: impl Fn(&mut App)` | 单选项。 |
| `switch` | `label: impl Into<SharedString>`<br>`checked: bool`<br>`handler: impl Fn(bool, &mut App)` | 开关项。 |
| `link` | `label: impl Into<SharedString>`<br>`handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 添加链接。 |
| `group_header` | `label: impl Into<SharedString>` | 分组标题(MenuGroupHeader)。 |
| `separator` | — | 分隔线。 |
| `submenu` | `label: impl Into<SharedString>`<br>`submenu: Menu` | 子菜单项。 |

#### MenuItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `label: impl Into<SharedString>` | 创建 MenuItem。 |
| `checkbox` | `label: impl Into<SharedString>`<br>`checked: bool` | 点击在 checked / !checked 之间切换。 |
| `radio` | `label: impl Into<SharedString>`<br>`checked: bool` | 点击选中(已选中时点击不改变)。 |
| `switch` | `label: impl Into<SharedString>`<br>`checked: bool` | 点击切换 checked。 |
| `link` | `label: impl Into<SharedString>` | 语义是链接(行为仍由点击回调决定)。 |
| `secondary_text` | `text: impl Into<SharedString>` | 设置副文本。 |
| `sub_text` | `text: impl Into<SharedString>` | 设置副文本。 |
| `submenu` | `submenu: Menu` | 子菜单。父项右侧显示「›」,点击后向右展开。 |
| `icon` | `icon: impl IntoElement` | 设置图标。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |
| `on_toggle` | `handler: impl Fn(bool, &mut App)` | 复选/开关项的状态变化回调。 |
| `on_select` | `handler: impl Fn(&mut App)` | 单选项的选中回调。 |
