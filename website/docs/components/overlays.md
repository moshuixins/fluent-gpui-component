---
title: 浮层
description: Popover、Tooltip、Menu、Dialog、AlertDialog、Drawer、TeachingPopover 与 Toast。
---

# 浮层

## Popover

```rust
use fluent_components::{Button, Popover, PopoverAppearance};

Popover::new("settings-popover")
    .appearance(PopoverAppearance::Normal)
    .with_arrow(true)
    .trigger(|open, _, _| {
        Button::new("settings")
            .label(if open { "Close" } else { "Open" })
            .into_any_element()
    })
    .content(|_, _| Text::new("Popover content").into_any_element());
```

- 4px 圆角、1px 透明描边、shadow16、6/8px 箭头
- trigger 点击、Esc、外部点击关闭；受控/非受控 250ms 淡出
- `size` 12/16/20、`padding`、`offset`、`anchor`
- 无 transform：10px 位移入场不可实现，改为淡入

## Tooltip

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

## Menu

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

## Dialog / AlertDialog

```rust
use fluent_components::{Dialog, AlertDialog, Button};

Dialog::new("rename")
    .open(open)
    .title("Rename file")
    .body(Text::new("Enter a new name."))
    .action(Button::new("cancel").label("Cancel"))
    .action(Button::new("save").label("Save").primary())
    .on_close(|_, _, cx| { /* 写回 open=false */ });
```

- 8px 圆角、shadow64、24px padding、maxWidth 600
- 焦点陷阱、Esc/遮罩关闭；250ms 淡入/淡出
- 无 transform：0.85→1 缩放不可实现
- AlertDialog 使用同一面板与模态行为，语义更严格

## Drawer

```rust
use fluent_components::{Drawer, DrawerPosition, DrawerSize};

Drawer::new("settings-drawer")
    .open(open)
    .position(DrawerPosition::End)
    .size(DrawerSize::Medium)
    .title("Settings")
    .separator(true)
    .child(Text::new("Drawer body"));
```

- start / end / bottom；small 320 / medium 592 / large 940 / full
- 焦点陷阱、Esc、遮罩关闭、焦点归还
- 400ms 滑入；关闭时 400ms 滑出 + 遮罩淡出后卸载
- 滑动用 inset 模拟 transform

## TeachingPopover

```rust
use fluent_components::{TeachingPopover, TeachingStep};

TeachingPopover::new("tour")
    .target(Button::new("start").label("Start tour"))
    .step(TeachingStep::new("Welcome", Text::new("Step one")))
    .step(TeachingStep::new("Next", Text::new("Step two")))
    .on_finish(|_, _| {});
```

步骤切换/首次打开时内容区 200ms 淡入；Back/Next/Finish、Esc/外部关闭。

## Toast / ToastHost

```rust
use fluent_components::{ToastHost, ToastIntent, ToastOptions};

let toast_host = cx.new(|_| ToastHost::new());

toast_host.update(cx, |host, cx| {
    host.show(
        ToastOptions::new("Saved")
            .intent(ToastIntent::Success)
            .body("Your changes are safe.")
            .timeout(Some(std::time::Duration::from_secs(5))),
        cx,
    );
});
```

- 320px、shadow8、1px 透明描边
- 测量高度后 200ms 进场、100ms 退场；栈内其余项平滑移动
- 悬停暂停计时，离开按剩余时间继续
- 最多 5 条，超限最旧项动画退出
