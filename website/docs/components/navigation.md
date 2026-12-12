---
title: 导航
description: Tabs、Breadcrumb、Accordion、Nav、NavDrawer、Toolbar 与 Tree。
---

# 导航

## Tabs

```rust
use fluent_components::{Tabs, TabSize, TabsAppearance};

Tabs::new("settings")
    .size(TabSize::Medium)
    .appearance(TabsAppearance::Transparent)
    .selected(0)
    .on_change(|index, _| println!("tab {index}"))
    .tab("General")
    .tab("Privacy")
    .tab("Advanced");
```

4 种 appearance：transparent / subtle / subtle-circular / filled-circular。
指示条 3px，由 strip 层统一绘制，用 300ms spring 跨 tab 滑动。

## Breadcrumb

```rust
use fluent_components::{Breadcrumb, BreadcrumbItem};

Breadcrumb::new("path")
    .item(BreadcrumbItem::new("root", "Home").href("/"))
    .item(BreadcrumbItem::new("lib", "Library"))
    .item(BreadcrumbItem::new("file", "Document").current(true))
    .max_items(4);
```

容器宽度不足或超过 `max_items` 时保留首项 + 末尾项，中间项进入 `…` Popover 菜单；宽度恢复自动展开。

## Accordion

```rust
use fluent_components::{Accordion, AccordionItem, AccordionSize};

Accordion::new("faq")
    .size(AccordionSize::Medium)
    .multiple(true)
    .item(AccordionItem::new(
        "one",
        "What is Fluent GPUI?",
        Text::new("A Fluent 2 component library for GPUI."),
    ));
```

展开/收起先测量内容高度，再做 200ms 高度 + 透明度过渡；收起动画结束才卸载。

## Nav

```rust
use fluent_components::{Nav, NavCategory, NavItem};

Nav::new("app-nav")
    .default_selected_value("home")
    .item(NavItem::new("home", "Home").icon(Icon::new(IconName::Checkmark)))
    .category(
        NavCategory::new("files", "Files")
            .item(NavItem::new("recent", "Recent"))
            .item(NavItem::new("shared", "Shared")),
    )
    .on_select(|value, _, _| println!("{value}"));
```

默认 `tabbable(false)`：单一 Tab 停靠点 + Up/Down/Home/End 移动、Left/Right 展开/收起分类。
`tabbable(true)` 时每项进入 Tab 序。`max_items` / `collapse_width` 把多余根级条目收进 More 菜单。

## NavDrawer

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

## Toolbar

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

## Tree

```rust
use fluent_components::{Tree, TreeNode, TreeSelectionMode, TreeSize};

Tree::new("files")
    .size(TreeSize::Medium)
    .selection_mode(TreeSelectionMode::Single)
    .node(
        TreeNode::new("src", "src")
            .expanded(true)
            .child(TreeNode::new("main", "main.rs"))
            .child(TreeNode::new("lib", "lib.rs")),
    )
    .on_select(|id, _, _| println!("{id}"));
```

Up/Down 移动，Left/Right 收起/展开，Enter 选择；`draggable(true)` + `on_move` 支持重排并显示 Before/After/Inside 指示。
