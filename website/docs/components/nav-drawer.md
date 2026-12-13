---
title: NavDrawer
description: NavDrawer 把 Nav 放进 Drawer，窄屏时从侧边滑出。
---

# NavDrawer

NavDrawer 把 Nav 放进 Drawer，窄屏时从侧边滑出。

<WasmDemo component="nav-drawer" />

## 用法

```rust
use fluent_components::{NavDrawer, NavDrawerSize, Nav};

NavDrawer::new("nav-drawer")
    .open(true)
    .size(NavDrawerSize::Small)
    .nav(Nav::new("drawer-nav").item(NavItem::new("home", "Home")))
    .on_open_change(|open, _, _| println!("{open}"));
```

默认宽 260px；显式 small 320 / medium 592 / large 940 / full。
无标题栏、关闭按钮与分隔线；焦点陷阱、Esc、遮罩关闭与 400ms 滑入/滑出复用 Drawer。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### NavDrawer

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 NavDrawer。 |
| `open` | `open: bool` | 设置受控开合状态。 |
| `position` | `position: DrawerPosition` | 设置位置。 |
| `size` | `size: NavDrawerSize` | 显式尺寸；不调用时使用 Fluent NavDrawer 默认宽度 260px。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `nav` | `nav: Nav` | 设置抽屉内的 Nav。比 .child(nav) 多一层作用：抽屉的 tabbable 会透传给 Nav(Fluent NavDrawer 的 tabbable 正是由 NavDrawer 传给 Nav)。 |
| `tabbable` | `tabbable: bool` | 是否让 Nav 中每一项都进入 Tab 序。默认 false:单一 Tab 停靠点，用方向键在项之间移动(与 Fluent Nav/NavDrawer 一致)。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |

### 参数

#### NavDrawerSize

显式尺寸。对应 Drawer 的 small 320 / medium 592 / large 940 / full。  与 Fluent 一致，NavDrawer 不传 size 时宽 260px；只有显式指定尺寸 才使用下面这组值。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium` | 中尺寸。 |
| `Large` | 大尺寸。 |
| `Full` | 占满窗口。 |
